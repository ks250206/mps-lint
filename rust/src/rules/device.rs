//! Port of `MpsLint/Rules/Device.lean`.

use super::fields::{Checks, line_of, warn};
use crate::model::Technique;
use crate::text::{decimal_sign, to_nat};

/// Hardware limits of a device, as EC-Lab 11.72.4 applied them to a virtual instrument of that
/// model on import. EC-Lab replaced each value beyond a limit and kept the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeviceProfile {
    pub name: &'static str,
    /// Highest EIS frequency as a power of ten in Hz, with its label.
    pub eis_ceiling: Option<(i128, &'static str)>,
    pub max_bandwidth: usize,
    /// I Range choices the device lacks; EC-Lab replaced them with 10 mA.
    pub missing_ranges: &'static [&'static str],
}

/// Profiles keyed by the header's `Device :` value. The VMP-300 kept fi = 10 MHz.
pub fn device_profile(device: Option<&str>) -> Option<DeviceProfile> {
    match device {
        Some("VMP3") => Some(DeviceProfile {
            name: "VMP3",
            eis_ceiling: Some((6, "1 MHz")),
            max_bandwidth: 7,
            missing_ranges: &["100 nA", "10 nA"],
        }),
        Some("VMP-300") => {
            Some(DeviceProfile { name: "VMP-300", eis_ceiling: None, max_bandwidth: 9, missing_ranges: &[] })
        }
        _ => None,
    }
}

fn unit_exponent(unit: &str) -> Option<i128> {
    match unit {
        "GHz" => Some(9),
        "MHz" => Some(6),
        "kHz" => Some(3),
        "Hz" => Some(0),
        "mHz" => Some(-3),
        "\u{b5}Hz" | "\u{3bc}Hz" | "uHz" => Some(-6),
        "nHz" => Some(-9),
        _ => None,
    }
}

/// An exponent this large decides every comparison below by its sign alone, since the other
/// terms are bounded by the length of a line.
const EXPONENT_CAP: i128 = 1_000_000_000_000_000_000_000_000_000_000;

/// Significant digits of a positive decimal and the power of ten of its last digit.
fn decimal_digits(s: &str) -> Option<(String, i128)> {
    if decimal_sign(s) != Some(1) {
        return None;
    }
    let body = s.strip_prefix('+').unwrap_or(s).to_ascii_lowercase();
    let parts: Vec<&str> = body.split('e').collect();
    let (mantissa, exponent) = match parts.as_slice() {
        [m] => (*m, 0),
        [m, e] => {
            let negative = e.starts_with('-');
            let digits = if negative || e.starts_with('+') { &e[1..] } else { e };
            let n = to_nat(digits)?;
            let magnitude = if n.digits().len() > 30 { EXPONENT_CAP } else { n.digits().parse().ok()? };
            (*m, if negative { -magnitude } else { magnitude })
        }
        _ => return None,
    };
    let mantissa = mantissa.replace(',', ".");
    let parts: Vec<&str> = mantissa.split('.').collect();
    let fraction = parts.get(1).copied().unwrap_or("");
    let joined = parts.concat();
    let digits = joined.trim_start_matches('0').to_string();
    Some((digits, exponent - fraction.len() as i128))
}

/// Whether a positive frequency exceeds 10^limit Hz, compared exactly; none if unreadable.
pub fn frequency_above(value: &str, unit: &str, limit: i128) -> Option<bool> {
    let scale = unit_exponent(unit)?;
    let (digits, last) = decimal_digits(value)?;
    let lead = digits.len() as i128 - 1 + last + scale; // power of ten of the leading digit
    if lead != limit {
        return Some(lead > limit);
    }
    // Same power of ten: only 1 followed by zeros equals the limit.
    let d = digits.as_bytes();
    Some(d.first() != Some(&b'1') || d.iter().skip(1).any(|&b| b != b'0'))
}

/// Warn when an EIS frequency exceeds the device's ceiling.
pub fn check_eis_ceiling(
    c: &mut Checks,
    device: Option<&DeviceProfile>,
    t: &Technique,
    key: &str,
    unit_key: &str,
    col: usize,
) {
    let Some(device) = device else { return };
    let Some((exponent, label)) = device.eis_ceiling else { return };
    let Some(value) = t.cell(key, col) else { return };
    let Some(unit) = t.cell(unit_key, col) else { return };
    if frequency_above(value, unit, exponent) == Some(true) {
        warn(
            c,
            line_of(t, key),
            "EIS-FREQ-MAX",
            format!(
                "{key} {value} {unit} at Ns {col} exceeds the {} upper limit of {label}; EC-Lab sets it to {label}",
                device.name
            ),
        );
    }
}

/// Bandwidth and I Range rows of any technique, against the device's choices.
pub fn check_device_rows(c: &mut Checks, device: Option<&DeviceProfile>, t: &Technique) {
    let Some(device) = device else { return };
    for row in &t.rows {
        for (col, cell) in row.cells.iter().enumerate() {
            if row.key == "Bandwidth"
                && let Some(n) = to_nat(cell)
                && n > device.max_bandwidth
            {
                warn(
                    c,
                    row.line,
                    "DEVICE-BANDWIDTH",
                    format!(
                        "Bandwidth {n} at Ns {col} exceeds the {} maximum; EC-Lab sets it to {}",
                        device.name, device.max_bandwidth
                    ),
                );
            }
            if row.key == "I Range" && device.missing_ranges.contains(&cell.as_str()) {
                warn(
                    c,
                    row.line,
                    "DEVICE-I-RANGE",
                    format!(
                        "I Range {cell} at Ns {col} is not available on the {}; EC-Lab sets it to 10 mA",
                        device.name
                    ),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_frequency_comparison() {
        assert_eq!(frequency_above("1.000", "MHz", 6), Some(false));
        assert_eq!(frequency_above("1e6", "Hz", 6), Some(false));
        assert_eq!(frequency_above("1.0000001", "MHz", 6), Some(true));
        assert_eq!(frequency_above("0,001", "GHz", 6), Some(false));
        assert_eq!(frequency_above("1e+7", "Hz", 6), Some(true));
        assert_eq!(frequency_above("1e99999999999999999999999999999999999", "Hz", 6), Some(true));
        assert_eq!(frequency_above("1e-99999999999999999999999999999999999", "GHz", 6), Some(false));
        assert_eq!(frequency_above("abc", "MHz", 6), None);
        assert_eq!(frequency_above("1", "V", 6), None);
    }
}
