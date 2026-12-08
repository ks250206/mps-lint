//! String and number primitives with the exact semantics of the Lean standard library (ASCII-only
//! case folding, `_` digit separators, …), so that both implementations read every file the same way.

use std::cmp::Ordering;
use std::fmt;

/// A Lean `Nat` read by `String.toNat?`: arbitrary precision, kept as canonical decimal digits
/// (no leading zeros, `"0"` for zero) so that huge values compare and print exactly.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Nat(String);

impl Nat {
    pub fn new(n: usize) -> Nat {
        Nat(n.to_string())
    }

    pub fn digits(&self) -> &str {
        &self.0
    }
}

impl From<usize> for Nat {
    fn from(n: usize) -> Nat {
        Nat::new(n)
    }
}

impl Ord for Nat {
    fn cmp(&self, other: &Nat) -> Ordering {
        self.0.len().cmp(&other.0.len()).then_with(|| self.0.cmp(&other.0))
    }
}

impl PartialOrd for Nat {
    fn partial_cmp(&self, other: &Nat) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq<usize> for Nat {
    fn eq(&self, other: &usize) -> bool {
        *self == Nat::new(*other)
    }
}

impl PartialOrd<usize> for Nat {
    fn partial_cmp(&self, other: &usize) -> Option<Ordering> {
        Some(self.cmp(&Nat::new(*other)))
    }
}

impl fmt::Display for Nat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// `String.toNat?`: nonempty ASCII digits, with single `_` separators between digits.
pub fn to_nat(s: &str) -> Option<Nat> {
    let mut last_was_digit = false;
    for b in s.bytes() {
        if b == b'_' {
            if !last_was_digit {
                return None;
            }
            last_was_digit = false;
        } else if b.is_ascii_digit() {
            last_was_digit = true;
        } else {
            return None;
        }
    }
    if !last_was_digit {
        return None;
    }
    let digits: String = s.bytes().filter(|&b| b != b'_').map(char::from).collect();
    let trimmed = digits.trim_start_matches('0');
    Some(Nat(if trimmed.is_empty() { "0".to_string() } else { trimmed.to_string() }))
}

/// `Char.isWhitespace`, the set `String.trimAscii` removes.
fn is_lean_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}

/// `String.trimAscii`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_lean_whitespace)
}

/// UTF-8 when the bytes are valid UTF-8 (strictly: no overlong forms or surrogates),
/// otherwise one character per byte (Latin-1), like `String.fromUTF8?` with the parser's fallback.
pub fn decode(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes.iter().map(|&b| char::from(b)).collect(),
    }
}

/// `String.drop 1` after a one-byte ASCII sign check.
fn drop_sign(s: &str) -> &str {
    if s.starts_with('+') || s.starts_with('-') { &s[1..] } else { s }
}

/// `decimalSign?`: validate decimal notation without rounding, underflow, or expanding exponents.
/// Returns 0 for a zero value, otherwise the sign of a leading `-`.
pub fn decimal_sign(s: &str) -> Option<i32> {
    let lower = drop_sign(s).to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('e').collect();
    let mantissa = match parts.as_slice() {
        [m] => *m,
        [m, e] => {
            to_nat(drop_sign(e))?;
            *m
        }
        _ => return None,
    };
    let replaced = mantissa.replace(',', ".");
    let parts: Vec<&str> = replaced.split('.').collect();
    if parts.len() > 2 {
        return None;
    }
    let digits = parts.concat();
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(if digits.bytes().all(|b| b == b'0') {
        0
    } else if s.starts_with('-') {
        -1
    } else {
        1
    })
}

/// `validDuration`: `h:m:s` with minutes and whole seconds below 60 and an optional fraction.
pub fn valid_duration(s: &str) -> bool {
    let [hours, minutes, seconds] = s.split(':').collect::<Vec<_>>()[..] else {
        return false;
    };
    let seconds = seconds.replace(',', ".");
    let parts: Vec<&str> = seconds.split('.').collect();
    if parts.len() > 2 {
        return false;
    }
    let whole = parts[0];
    if !parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())) {
        return false;
    }
    to_nat(hours).is_some() && to_nat(minutes).is_some_and(|m| m < 60) && to_nat(whole).is_some_and(|w| w < 60)
}

/// `durationIsZero?`.
pub fn duration_is_zero(s: &str) -> Option<bool> {
    if !valid_duration(s) {
        return None;
    }
    Some(!s.bytes().any(|b| (b'1'..=b'9').contains(&b)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lean_to_nat() {
        assert_eq!(to_nat("1_0"), Some(Nat::new(10)));
        assert_eq!(to_nat("007"), Some(Nat::new(7)));
        assert_eq!(to_nat("0"), Some(Nat::new(0)));
        for bad in ["", "_1", "1__0", "1_", "+1", " 1", "１"] {
            assert_eq!(to_nat(bad), None, "{bad}");
        }
        let huge = to_nat("000123456789012345678901234567890").unwrap();
        assert_eq!(huge.to_string(), "123456789012345678901234567890");
        assert!(huge > 9999);
    }

    #[test]
    fn lean_trim_and_decode() {
        assert_eq!(trim(" \t\r\na b\r\n"), "a b");
        assert_eq!(trim("\x0b a \x0c"), "\x0b a \x0c");
        assert_eq!(decode(b"\xc2\xb5A"), "\u{b5}A");
        assert_eq!(decode(b"\xb5A"), "\u{b5}A");
        assert_eq!(decode(b"\xed\xa0\x80"), "\u{ed}\u{a0}\u{80}");
        assert_eq!(decode(b"\xc0\xaf"), "\u{c0}\u{af}");
    }

    #[test]
    fn decimal_notation() {
        assert_eq!(decimal_sign("+2.5e1"), Some(1));
        assert_eq!(decimal_sign("-0.0e5"), Some(0));
        assert_eq!(decimal_sign("1,25"), Some(1));
        assert_eq!(decimal_sign("-x"), None);
        assert_eq!(decimal_sign("2e+"), None);
        assert_eq!(decimal_sign("1E1_0"), Some(1));
        assert_eq!(decimal_sign("."), None);
        assert_eq!(decimal_sign("-.5"), Some(-1));
    }

    #[test]
    fn durations() {
        assert!(valid_duration("49:03:24.25"));
        assert!(valid_duration("0:01:43,25"));
        assert!(!valid_duration("1:60:00"));
        assert!(!valid_duration("0:00:60"));
        assert!(valid_duration("1_0:5_9:00"));
        assert_eq!(duration_is_zero("0:00:00.000"), Some(true));
        assert_eq!(duration_is_zero("0:00:00.001"), Some(false));
        assert_eq!(duration_is_zero("x"), None);
    }
}
