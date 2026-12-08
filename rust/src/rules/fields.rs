//! Counterpart of `MpsLint/Rules/Fields.lean`.

use crate::model::{Diagnostic, Severity, Technique};
use crate::text::{Nat, decimal_sign, to_nat, valid_duration};

/// The diagnostics collected so far (Lean's `Checks := StateM (Array Diagnostic)`).
pub type Checks = Vec<Diagnostic>;

pub fn report(c: &mut Checks, line: usize, code: &str, msg: impl Into<String>) {
    c.push(Diagnostic::new(line, code, msg, Severity::Error));
}

pub fn warn(c: &mut Checks, line: usize, code: &str, msg: impl Into<String>) {
    c.push(Diagnostic::new(line, code, msg, Severity::Warning));
}

pub use warn as uncovered;

/// The line of a row that the caller has already found a cell in.
pub(crate) fn line_of(t: &Technique, key: &str) -> usize {
    t.row(key).expect("row exists when one of its cells was read").line
}

/// Report the sequence even if the offending row (and hence its line) is absent.
pub fn required_cell<'t>(c: &mut Checks, t: &'t Technique, key: &str, col: usize) -> Option<&'t str> {
    let row = t.row(key);
    let cell = row.and_then(|r| r.cells.get(col));
    if let Some(value) = cell.filter(|v| !v.is_empty()) {
        return Some(value);
    }
    let line = row.map_or(t.line, |r| r.line);
    report(c, line, "MPS-REQUIRED", format!("missing {key} (column {})", col + 1));
    None
}

pub fn natural_plus(c: &mut Checks, t: &Technique, key: &str, col: usize, allow_plus: bool) -> Option<Nat> {
    let s = required_cell(c, t, key, col)?;
    let digits = if allow_plus && s.starts_with('+') { &s[1..] } else { s };
    if let Some(n) = to_nat(digits) {
        return Some(n);
    }
    report(c, line_of(t, key), "MPS-INTEGER", format!("{key} needs a nonnegative integer (column {})", col + 1));
    None
}

pub fn natural(c: &mut Checks, t: &Technique, key: &str, col: usize) -> Option<Nat> {
    natural_plus(c, t, key, col, false)
}

/// Significant digits after the decimal point of a plain decimal, ignoring trailing zeros: 4 for `0.0785`, 3 for
/// `0.1570`. None for other notations.
pub fn fraction_digits(s: &str) -> Option<usize> {
    decimal_sign(s)?;
    if s.contains(['e', 'E']) {
        return None;
    }
    let replaced = s.replace(',', ".");
    match replaced.split('.').collect::<Vec<_>>().as_slice() {
        [_] => Some(0),
        [_, frac] => Some(frac.trim_end_matches('0').chars().count()),
        _ => None,
    }
}

/// EC-Lab 11.50 saved MB control, limit and record values and GCPL `Is` with three decimals:
/// 0.0785 became 0.079 and 3.6125 became 3.612, while 78.5 uA kept its value.
pub fn check_three_decimals(c: &mut Checks, release: &str, t: &Technique, key: &str, col: usize) {
    let Some(row) = t.row(key) else { return };
    let Some(value) = row.cells.get(col) else { return };
    if fraction_digits(value).is_some_and(|n| n > 3) {
        warn(
            c,
            row.line,
            "DECIMALS",
            format!(
                "EC-Lab {release} saves {key} '{value}' at Ns {col} with three decimals and rounds the rest; write it in a smaller unit"
            ),
        );
    }
}

pub fn number_cell(c: &mut Checks, t: &Technique, key: &str, col: usize, positive: bool) {
    if let Some(value) = required_cell(c, t, key, col) {
        let sign = decimal_sign(value);
        if sign.is_none() || (positive && sign != Some(1)) {
            let expected = if positive { "a positive number" } else { "a number" };
            report(c, line_of(t, key), "MPS-QUANTITY", format!("{key} needs {expected} (column {})", col + 1));
        }
    }
}

pub fn quantity(c: &mut Checks, t: &Technique, key: &str, unit: &str, col: usize, positive: bool) {
    number_cell(c, t, key, col, positive);
    required_cell(c, t, unit, col);
}

pub fn is_current_unit(s: &str) -> bool {
    ["A", "mA", "\u{b5}A", "\u{3bc}A", "uA", "nA", "pA", "fA"].contains(&s)
}

/// References EC-Lab 11.72.4 kept for a potential. It saved an unknown one (for example `Li`) as Eoc.
pub const POTENTIAL_REFERENCES: [&str; 4] = ["Ref", "Eoc", "Ectrl", "Emeas"];

/// References EC-Lab 11.72.4 kept for a current. It saved an unknown one (for example `Ref`) as <None>.
pub const CURRENT_REFERENCES: [&str; 2] = ["<None>", "Ictrl"];

/// Warn when a reference cell holds a name EC-Lab replaces.
pub fn check_reference(c: &mut Checks, release: &str, line: usize, place: &str, value: &str, choices: &[&str]) {
    if value.is_empty() || choices.contains(&value) {
        return;
    }
    let choices = choices.join(", ");
    if POTENTIAL_REFERENCES.contains(&value) || CURRENT_REFERENCES.contains(&value) {
        warn(
            c,
            line,
            "VS-REFERENCE",
            format!("'{value}' at {place} is not a reference EC-Lab {release} keeps here ({choices})"),
        );
    } else {
        warn(
            c,
            line,
            "VS-REFERENCE",
            format!(
                "EC-Lab {release} does not know reference '{value}' at {place} and replaces it (Eoc for a potential, <None> for a current); use {choices}"
            ),
        );
    }
}

pub fn required_unit(c: &mut Checks, t: &Technique, key: &str, col: usize, code: &str, accept: impl Fn(&str) -> bool) {
    if let Some(unit) = required_cell(c, t, key, col)
        && !accept(unit)
    {
        report(c, line_of(t, key), code, format!("invalid {key} for Ns {col}"));
    }
}

pub fn duration(c: &mut Checks, t: &Technique, key: &str, col: usize) {
    if let Some(value) = required_cell(c, t, key, col)
        && !valid_duration(value)
    {
        report(c, line_of(t, key), "MPS-DURATION", format!("invalid {key} duration (column {})", col + 1));
    }
}

pub fn flag(c: &mut Checks, t: &Technique, key: &str, col: usize) -> Option<bool> {
    let n = natural(c, t, key, col)?;
    if n <= 1 {
        return Some(n == 1);
    }
    report(c, line_of(t, key), "MPS-FLAG", format!("{key} must be 0 or 1 (column {})", col + 1));
    None
}

#[cfg(test)]
mod tests {
    use super::fraction_digits;

    #[test]
    fn fraction_digits_ignore_trailing_zeros() {
        assert_eq!(fraction_digits("0.0785"), Some(4));
        assert_eq!(fraction_digits("0.1570"), Some(3));
        assert_eq!(fraction_digits("-3,6125"), Some(4));
        assert_eq!(fraction_digits("78"), Some(0));
        assert_eq!(fraction_digits("78."), Some(0));
        assert_eq!(fraction_digits("1.2345e1"), None);
        assert_eq!(fraction_digits("1.2345E1"), None);
        assert_eq!(fraction_digits("abc"), None);
    }
}
