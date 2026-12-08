//! Counterpart of `MpsLint/Rules/ModularControl.lean`.

use super::fields::{
    Checks, duration, is_current_unit, line_of, natural, number_cell, report, required_cell, required_unit,
};
use super::sequences::sequence_target;
use crate::model::Technique;
use crate::text::decimal_sign;

fn is_rate_unit(numerator: impl Fn(&str) -> bool, s: &str) -> bool {
    match s.split('/').collect::<Vec<_>>().as_slice() {
        [unit, time] => numerator(unit) && ["ms", "s", "mn", "min", "h"].contains(time),
        _ => false,
    }
}

/// EC-Lab serializes a disabled current or voltage limit as "pass".
fn modular_limit(c: &mut Checks, t: &Technique, key: &str, col: usize, current: bool) {
    let Some(value) = required_cell(c, t, key, col) else { return };
    if ["pass", "p"].contains(&value.to_ascii_lowercase().as_str()) {
        return;
    }
    if decimal_sign(value).is_none() {
        report(c, line_of(t, key), "MPS-QUANTITY", format!("{key} needs a number or pass at Ns {col}"));
    }
    if current {
        required_unit(c, t, &format!("unit {key}"), col, "MOD-UNIT", is_current_unit);
    }
}

fn modular_current(c: &mut Checks, t: &Technique, key: &str, col: usize) {
    number_cell(c, t, key, col, false);
    required_unit(c, t, &format!("unit {key}"), col, "MOD-UNIT", is_current_unit);
}

pub fn check_modular_control(c: &mut Checks, t: &Technique) {
    let Some(size) = t.sequence_count() else {
        report(c, t.line, "MOD-NS", "missing sequence table or ambiguous headerless width");
        return;
    };
    let galvano = t.name == "Modular Galvano";
    for col in 0..size {
        match natural(c, t, "Mode", col) {
            Some(n) if n == 0 => duration(c, t, "tR (h:m:s)", col),
            Some(n) if n == 1 => {
                duration(c, t, "ts (h:m:s)", col);
                if galvano {
                    modular_current(c, t, "Is", col);
                    modular_limit(c, t, "EL (V)", col, false);
                } else {
                    number_cell(c, t, "Es (V)", col, false);
                    for key in ["Imin", "Imax"] {
                        modular_limit(c, t, key, col, true);
                    }
                }
            }
            Some(n) if n == 2 => {
                if galvano {
                    number_cell(c, t, "dI/dt", col, true);
                    required_unit(c, t, "dunit dI/dt", col, "MOD-UNIT", |s| is_rate_unit(is_current_unit, s));
                    for key in ["Ii", "If"] {
                        modular_current(c, t, key, col);
                    }
                    modular_limit(c, t, "EL (V)", col, false);
                } else {
                    number_cell(c, t, "dE/dt", col, true);
                    let volts = |u: &str| ["V", "mV", "\u{b5}V", "\u{3bc}V", "uV"].contains(&u);
                    required_unit(c, t, "dE/dt unit", col, "MOD-UNIT", |s| is_rate_unit(volts, s));
                    for key in ["Ei (V)", "Ef (V)"] {
                        number_cell(c, t, key, col, false);
                    }
                }
            }
            Some(_) => report(c, line_of(t, "Mode"), "MOD-MODE", format!("expected Mode 0, 1 or 2 at Ns {col}")),
            None => {}
        }
        if natural(c, t, "nc cycles", col).is_some_and(|n| n > 0) {
            sequence_target(c, t, "goto Ns'", col, size, true, false);
        }
    }
    // The manual specifies one acquisition range and bandwidth for the whole table.
    for key in ["I Range", "Bandwidth"] {
        if let Some(row) = t.row(key)
            && let Some(first) = row.cells.first()
            && row.cells.iter().any(|cell| cell != first)
        {
            report(c, row.line, "MOD-SHARED", format!("{key} must be the same across all sequences"));
        }
    }
}
