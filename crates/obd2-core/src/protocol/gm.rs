//! GM Class 2 fault records and LLY Mode 22 measurement conversions.
//! Probe definitions, scheduling and experimental routes stay in the client.
use super::dtc::{Dtc, DtcStatus};
use std::fmt;

pub const POSITIVE_REPORT_DTCS_BY_STATUS: u8 = 0x59;
pub const POSITIVE_MODE_22_READ_DATA_BY_ID: u8 = 0x62;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GmClass2Status {
    pub raw: u8,
    pub warning_indicator_requested: bool,
    pub pending: bool,
    pub old: bool,
    pub history: bool,
    pub current: bool,
    pub immature: bool,
    pub reserved: u8,
}

impl GmClass2Status {
    pub fn from_byte(raw: u8) -> Self {
        Self {
            raw,
            warning_indicator_requested: (raw & 0x80) != 0,
            pending: (raw & 0x40) != 0,
            old: (raw & 0x20) != 0,
            history: (raw & 0x10) != 0,
            current: (raw & 0x02) != 0,
            immature: (raw & 0x01) != 0,
            reserved: raw & 0x0C,
        }
    }

    pub fn labels(self) -> Vec<&'static str> {
        let mut labels = Vec::with_capacity(7);
        if self.warning_indicator_requested {
            labels.push("mil");
        }
        if self.pending {
            labels.push("pending");
        }
        if self.old {
            labels.push("old");
        }
        if self.history {
            labels.push("history");
        }
        if self.current {
            labels.push("current");
        }
        if self.immature {
            labels.push("immature");
        }
        if self.reserved != 0 {
            labels.push("reserved");
        }
        labels
    }

    pub fn display_flags(self) -> String {
        let labels = self.labels();
        if labels.is_empty() {
            "none".to_string()
        } else {
            labels.join("|")
        }
    }

    pub fn generic_status(self) -> DtcStatus {
        // This is only a coarse UI bucket. The original GM status byte must be
        // retained separately; it is not the UDS status-byte layout.
        if self.pending {
            DtcStatus::Pending
        } else {
            DtcStatus::Stored
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmClass2DtcRecord {
    pub dtc: Dtc,
    pub raw: [u8; 3],
    pub status: GmClass2Status,
}

impl GmClass2DtcRecord {
    pub fn into_dtc(mut self, module: Option<&str>) -> Dtc {
        self.dtc.status = self.status.generic_status();
        if let Some(module) = module {
            self.dtc.source_module = Some(module.to_string());
        }
        self.dtc.notes = Some(format!(
            "GM Class 2 status 0x{:02X}: {}",
            self.status.raw,
            self.status.display_flags()
        ));
        self.dtc
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GmClass2DecodeError {
    NegativeResponse { service: u8, nrc: u8 },
    UnexpectedPayloadLength { len: usize, payload: Vec<u8> },
}

impl fmt::Display for GmClass2DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NegativeResponse { service, nrc } => write!(
                f,
                "vehicle rejected service {service:02X} with code {nrc:02X}"
            ),
            Self::UnexpectedPayloadLength { len, payload } => {
                write!(
                    f,
                    "unsupported GM Class 2 DTC payload length {len}: {}",
                    hex_bytes(payload)
                )
            }
        }
    }
}

impl std::error::Error for GmClass2DecodeError {}

pub fn decode_class2_dtcs(payload: &[u8]) -> Result<Vec<GmClass2DtcRecord>, GmClass2DecodeError> {
    if let [0x7F, 0x19, nrc, ..] = payload {
        return Err(GmClass2DecodeError::NegativeResponse {
            service: 0x19,
            nrc: *nrc,
        });
    }
    let payload = positive_payload(payload);
    if payload.is_empty() {
        return Ok(Vec::new());
    }

    if payload.len() % 3 != 0 {
        return Err(GmClass2DecodeError::UnexpectedPayloadLength {
            len: payload.len(),
            payload: payload.to_vec(),
        });
    }

    let mut records = Vec::with_capacity(payload.len() / 3);
    for chunk in payload.chunks_exact(3) {
        if chunk == [0x00, 0x00, 0x00] {
            continue;
        }
        let status = GmClass2Status::from_byte(chunk[2]);
        let mut dtc = Dtc::from_bytes(chunk[0], chunk[1]);
        dtc.status = status.generic_status();
        records.push(GmClass2DtcRecord {
            raw: [chunk[0], chunk[1], chunk[2]],
            dtc,
            status,
        });
    }
    Ok(records)
}

fn positive_payload(payload: &[u8]) -> &[u8] {
    if payload.len() % 3 == 1 && payload.first().copied() == Some(POSITIVE_REPORT_DTCS_BY_STATUS) {
        &payload[1..]
    } else {
        payload
    }
}

pub fn hex_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write;
        write!(&mut out, "{byte:02X}").expect("write to string");
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GmRxd {
    pub raw: &'static str,
    pub byte_index: usize,
    pub bit_width: u8,
}

impl GmRxd {
    pub const fn new(raw: &'static str, byte_index: usize, bit_width: u8) -> Self {
        Self {
            raw,
            byte_index,
            bit_width,
        }
    }

    pub fn from_scangauge(raw: &'static str) -> Result<Self, GmEnhancedDecodeError> {
        if !raw.is_ascii() || raw.len() != 4 {
            return Err(GmEnhancedDecodeError::InvalidRxd { raw });
        }
        let selector = parse_hex_byte(&raw[0..2])?;
        let bit_width = parse_hex_byte(&raw[2..4])?;
        let Some(byte_index) = selector.checked_sub(0x30) else {
            return Err(GmEnhancedDecodeError::InvalidRxd { raw });
        };
        if bit_width != 8 && bit_width != 16 {
            return Err(GmEnhancedDecodeError::UnsupportedRxdWidth { bit_width });
        }
        Ok(Self {
            raw,
            byte_index: byte_index as usize,
            bit_width,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GmMth {
    pub raw: &'static str,
    pub multiplier: i16,
    pub divisor: i16,
    pub offset: i16,
}

impl GmMth {
    pub const fn new(raw: &'static str, multiplier: i16, divisor: i16, offset: i16) -> Self {
        Self {
            raw,
            multiplier,
            divisor,
            offset,
        }
    }

    pub fn from_scangauge(raw: &'static str) -> Result<Self, GmEnhancedDecodeError> {
        if !raw.is_ascii() || raw.len() != 12 {
            return Err(GmEnhancedDecodeError::InvalidMth { raw });
        }
        let mut bytes = [0u8; 6];
        for (index, byte) in bytes.iter_mut().enumerate() {
            let start = index * 2;
            *byte = parse_hex_byte(&raw[start..start + 2])?;
        }
        Ok(Self {
            raw,
            multiplier: i16::from_be_bytes([bytes[0], bytes[1]]),
            divisor: i16::from_be_bytes([bytes[2], bytes[3]]),
            offset: i16::from_be_bytes([bytes[4], bytes[5]]),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GmOutputScale {
    /// Converts the source's displayed unit into the definition's physical unit.
    pub unit_multiplier: u16,
}

impl GmOutputScale {
    pub const IDENTITY: Self = Self::new(1);

    pub const fn new(unit_multiplier: u16) -> Self {
        Self { unit_multiplier }
    }

    fn apply(self, value: f64, decimal_places: u8) -> f64 {
        value * f64::from(self.unit_multiplier) / 10_f64.powi(i32::from(decimal_places))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GmDecodeKind {
    RxdMth {
        rxd: GmRxd,
        mth: GmMth,
        output_scale: GmOutputScale,
    },
    RxdUnsigned {
        rxd: GmRxd,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GmEnhancedDecodeError {
    InvalidHexByte {
        text: String,
    },
    InvalidRxd {
        raw: &'static str,
    },
    InvalidMth {
        raw: &'static str,
    },
    UnsupportedRxdWidth {
        bit_width: u8,
    },
    PayloadTooShort {
        did: u16,
        rxd: &'static str,
        needed: usize,
        actual: usize,
    },
    MthZeroDivisor {
        raw: &'static str,
    },
    MismatchedPositiveResponse {
        expected_did: u16,
        response_did: u16,
    },
}

impl fmt::Display for GmEnhancedDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHexByte { text } => write!(f, "invalid hex byte {text:?}"),
            Self::InvalidRxd { raw } => write!(f, "invalid ScanGauge RXD {raw}"),
            Self::InvalidMth { raw } => write!(f, "invalid ScanGauge MTH {raw}"),
            Self::UnsupportedRxdWidth { bit_width } => {
                write!(f, "unsupported RXD width {bit_width} bits")
            }
            Self::PayloadTooShort {
                did,
                rxd,
                needed,
                actual,
            } => write!(
                f,
                "payload for DID 0x{did:04X} is too short for RXD {rxd}: need {needed}, got {actual}"
            ),
            Self::MthZeroDivisor { raw } => write!(f, "ScanGauge MTH {raw} has zero divisor"),
            Self::MismatchedPositiveResponse {
                expected_did,
                response_did,
            } => write!(
                f,
                "positive response DID 0x{response_did:04X} does not match expected DID 0x{expected_did:04X}"
            ),
        }
    }
}

impl std::error::Error for GmEnhancedDecodeError {}
const RXD_3008: GmRxd = GmRxd::new("3008", 0, 8);
const RXD_3010: GmRxd = GmRxd::new("3010", 0, 16);
const MTH_TEMP_F: GmMth = GmMth::new("00090005FFD8", 9, 5, -40);
const MTH_OIL_PSI: GmMth = GmMth::new("001D00320000", 29, 50, 0);
const MTH_RAIL_KPSI: GmMth = GmMth::new("0091000A0000", 145, 10, 0);
const OUTPUT_IDENTITY: GmOutputScale = GmOutputScale::IDENTITY;
const OUTPUT_RAIL_PSI: GmOutputScale = GmOutputScale::new(1_000);
const MTH_PERCENT: GmMth = GmMth::new("006400FF0000", 100, 255, 0);
const MTH_PULSE_MS: GmMth = GmMth::new("00C800830000", 200, 131, 0);
const MTH_BALANCE_MM3: GmMth = GmMth::new("00050020EC00", 5, 32, -5120);
pub fn select_rxd_raw(did: u16, payload: &[u8], rxd: GmRxd) -> Result<u32, GmEnhancedDecodeError> {
    let width_bytes = usize::from(rxd.bit_width) / 8;
    let needed = rxd.byte_index.saturating_add(width_bytes);
    if payload.len() < needed {
        return Err(GmEnhancedDecodeError::PayloadTooShort {
            did,
            rxd: rxd.raw,
            needed,
            actual: payload.len(),
        });
    }

    match rxd.bit_width {
        8 => Ok(u32::from(payload[rxd.byte_index])),
        16 => Ok(u32::from(u16::from_be_bytes([
            payload[rxd.byte_index],
            payload[rxd.byte_index + 1],
        ]))),
        bit_width => Err(GmEnhancedDecodeError::UnsupportedRxdWidth { bit_width }),
    }
}

pub fn apply_mth(raw: u32, mth: GmMth) -> Result<f64, GmEnhancedDecodeError> {
    if mth.divisor == 0 {
        return Err(GmEnhancedDecodeError::MthZeroDivisor { raw: mth.raw });
    }
    Ok((raw as f64 * f64::from(mth.multiplier) / f64::from(mth.divisor)) + f64::from(mth.offset))
}

fn parse_hex_byte(text: &str) -> Result<u8, GmEnhancedDecodeError> {
    u8::from_str_radix(text, 16).map_err(|_| GmEnhancedDecodeError::InvalidHexByte {
        text: text.to_string(),
    })
}

/// Conversion metadata for the LLY ECM and Allison TCM. RXF carries
/// the source display's decimal placement, separate from MTH arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlySignal {
    pub unit: &'static str,
    pub decode: GmDecodeKind,
    pub decimal_places: u8,
}

pub const fn lly_signal(did: u16) -> Option<LlySignal> {
    let (unit, rxd, mth, output_scale, decimal_places) = match did {
        0x1940 | 0x114C => ("deg F", RXD_3008, MTH_TEMP_F, OUTPUT_IDENTITY, 0),
        0x1470 => ("psi", RXD_3008, MTH_OIL_PSI, OUTPUT_IDENTITY, 0),
        0x163D | 0x163E => ("psi", RXD_3008, MTH_RAIL_KPSI, OUTPUT_RAIL_PSI, 2),
        0x1540 | 0x1543 => ("%", RXD_3008, MTH_PERCENT, OUTPUT_IDENTITY, 0),
        0x1193..=0x119A => ("ms", RXD_3010, MTH_PULSE_MS, OUTPUT_IDENTITY, 2),
        0x162F..=0x1636 => ("mm3", RXD_3010, MTH_BALANCE_MM3, OUTPUT_IDENTITY, 1),
        0x1251 | 0x1542 => {
            return Some(LlySignal {
                unit: "kPa abs",
                decode: GmDecodeKind::RxdUnsigned { rxd: RXD_3008 },
                decimal_places: 0,
            })
        }
        _ => return None,
    };
    Some(LlySignal {
        unit,
        decode: GmDecodeKind::RxdMth {
            rxd,
            mth,
            output_scale,
        },
        decimal_places,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measurement<'a> {
    pub selected: &'a [u8],
    pub raw: u32,
    pub value: f64,
    pub unit: &'static str,
}

impl LlySignal {
    pub const fn rxd(&self) -> GmRxd {
        match self.decode {
            GmDecodeKind::RxdUnsigned { rxd } | GmDecodeKind::RxdMth { rxd, .. } => rxd,
        }
    }
    /// Accept the full positive response or the service-stripped adapter data.
    /// A sole 01 may itself be a complete one-byte reading.
    pub fn data<'a>(
        &self,
        did: u16,
        selector: &[u8],
        mut data: &'a [u8],
    ) -> Result<&'a [u8], GmEnhancedDecodeError> {
        let rxd = self.rxd();
        let size = rxd
            .byte_index
            .saturating_add(usize::from(rxd.bit_width) / 8);
        if let [POSITIVE_MODE_22_READ_DATA_BY_ID, hi, lo, rest @ ..] = data {
            let response_did = u16::from_be_bytes([*hi, *lo]);
            if response_did != did {
                return Err(GmEnhancedDecodeError::MismatchedPositiveResponse {
                    expected_did: did,
                    response_did,
                });
            }
            data = rest;
        }
        if data.len() != size {
            if let Some(tail) = data.strip_prefix(selector) {
                data = tail;
            }
        }
        Ok(data)
    }
    pub fn decode<'a>(
        &self,
        did: u16,
        selector: &[u8],
        payload: &'a [u8],
    ) -> Result<Measurement<'a>, GmEnhancedDecodeError> {
        let data = self.data(did, selector, payload)?;
        let rxd = self.rxd();
        let raw = select_rxd_raw(did, data, rxd)?;
        let selected = &data[rxd.byte_index..rxd.byte_index + usize::from(rxd.bit_width) / 8];
        let value = match self.decode {
            GmDecodeKind::RxdUnsigned { .. } => f64::from(raw),
            GmDecodeKind::RxdMth {
                mth, output_scale, ..
            } => output_scale.apply(apply_mth(raw, mth)?, self.decimal_places),
        };
        Ok(Measurement {
            selected,
            raw,
            value,
            unit: self.unit,
        })
    }
}
