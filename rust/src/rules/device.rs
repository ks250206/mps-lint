//! Counterpart of `MpsLint/Rules/Device.lean`.

use super::fields::{Checks, line_of, warn};
use crate::model::{Technique, release_in};
use crate::text::{Nat, decimal_sign, to_nat};

/// Hardware limits of a device, as EC-Lab 11.50, 11.62.9 and 11.72.4 applied them to a virtual
/// instrument of that model on import. EC-Lab replaced each value beyond a limit and kept the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeviceProfile {
    pub name: &'static str,
    /// Highest EIS frequency as digits × 10^exponent Hz, with its label.
    pub eis_ceiling: Option<(u64, i128, &'static str)>,
    pub max_bandwidth: usize,
    /// I Range choices the device lacks; EC-Lab replaced them with 10 mA.
    pub missing_ranges: &'static [&'static str],
}

/// Profiles keyed by the header's `Device :` value and the release that wrote the file. The VMP-300
/// capped fi at 7 MHz in 11.50 and 11.62.9 and kept 10 MHz in 11.72.4.
pub fn device_profile(device: Option<&str>, release: Option<&(Nat, Nat)>) -> Option<DeviceProfile> {
    match device {
        Some("VMP3") => Some(DeviceProfile {
            name: "VMP3",
            eis_ceiling: Some((1, 6, "1 MHz")),
            max_bandwidth: 7,
            missing_ranges: &["100 nA", "10 nA"],
        }),
        Some("VMP-300") => {
            let capped = release.is_some_and(|r| release_in(r, &[(11, 50), (11, 62)]));
            let eis_ceiling = if capped { Some((7, 6, "7 MHz")) } else { None };
            Some(DeviceProfile { name: "VMP-300", eis_ceiling, max_bandwidth: 9, missing_ranges: &[] })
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

/// Whether a positive frequency exceeds `digits × 10^exponent` Hz, compared exactly; none if unreadable.
pub fn frequency_above(value: &str, unit: &str, limit: (u64, i128)) -> Option<bool> {
    let scale = unit_exponent(unit)?;
    let (digits, last) = decimal_digits(value)?;
    let (mantissa, exponent) = limit;
    let ceiling = mantissa.to_string();
    // Powers of ten of the leading digits.
    let lead = digits.len() as i128 - 1 + last + scale;
    let ceiling_lead = ceiling.len() as i128 - 1 + exponent;
    if lead != ceiling_lead {
        return Some(lead > ceiling_lead);
    }
    // Same power of ten: compare the digits, padded with zeros to the same length.
    let width = digits.len().max(ceiling.len());
    let pad = |s: &str| format!("{s:0<width$}");
    Some(pad(&ceiling) < pad(&digits))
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
    let Some((mantissa, exponent, label)) = device.eis_ceiling else { return };
    let Some(value) = t.cell(key, col) else { return };
    let Some(unit) = t.cell(unit_key, col) else { return };
    if frequency_above(value, unit, (mantissa, exponent)) == Some(true) {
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

/// I Range names EC-Lab 11.72.4 kept on a VMP-300 channel. It saved `100 µA` as 10 mA ("shunt 12 A is not
/// available"), and earlier probes saw 1 nA, 400 mA and 10 A replaced as well.
const VMP_RANGES: [&str; 10] = ["Auto", "1 A", "100 mA", "10 mA", "1 mA", "100 uA", "10 uA", "1 uA", "100 nA", "10 nA"];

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
            } else if row.key == "I Range" && !cell.is_empty() && !VMP_RANGES.contains(&cell.as_str()) {
                let ascii = cell.replace(['\u{b5}', '\u{3bc}'], "u");
                let advice =
                    if VMP_RANGES.contains(&ascii.as_str()) { format!("; write '{ascii}'") } else { String::new() };
                warn(
                    c,
                    row.line,
                    "DEVICE-I-RANGE",
                    format!(
                        "I Range '{cell}' at Ns {col} is not an I Range name of the {}; EC-Lab replaces it{advice}",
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
        let one_mhz = (1, 6);
        assert_eq!(frequency_above("1.000", "MHz", one_mhz), Some(false));
        assert_eq!(frequency_above("1e6", "Hz", one_mhz), Some(false));
        assert_eq!(frequency_above("1.0000001", "MHz", one_mhz), Some(true));
        assert_eq!(frequency_above("0,001", "GHz", one_mhz), Some(false));
        assert_eq!(frequency_above("1e+7", "Hz", one_mhz), Some(true));
        assert_eq!(frequency_above("1e99999999999999999999999999999999999", "Hz", one_mhz), Some(true));
        assert_eq!(frequency_above("1e-99999999999999999999999999999999999", "GHz", one_mhz), Some(false));
        assert_eq!(frequency_above("abc", "MHz", one_mhz), None);
        assert_eq!(frequency_above("1", "V", one_mhz), None);
        let seven_mhz = (7, 6);
        assert_eq!(frequency_above("7.000", "MHz", seven_mhz), Some(false));
        assert_eq!(frequency_above("6.9999999", "MHz", seven_mhz), Some(false));
        assert_eq!(frequency_above("0,007", "GHz", seven_mhz), Some(false));
        assert_eq!(frequency_above("7.0000001", "MHz", seven_mhz), Some(true));
        assert_eq!(frequency_above("7001", "kHz", seven_mhz), Some(true));
        assert_eq!(frequency_above("8e6", "Hz", seven_mhz), Some(true));
        assert_eq!(frequency_above("70", "MHz", seven_mhz), Some(true));
        assert_eq!(frequency_above("9.9", "MHz", (10, 6)), Some(false));
        assert_eq!(frequency_above("10.5", "MHz", (10, 6)), Some(true));
    }
}
