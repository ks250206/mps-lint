//! Port of `MpsLint/Rules/ModuloBat.lean`.

use std::collections::HashSet;

use super::device::{DeviceProfile, check_eis_ceiling};
use super::fields::{
    Checks, is_current_unit, line_of, natural, number_cell, quantity, report, required_cell, required_unit, uncovered,
    warn,
};
use super::sequences::sequence_target;
use crate::model::Technique;
use crate::text::decimal_sign;

fn check_native_unit(c: &mut Checks, release: &str, t: &Technique, key: &str, col: usize, units: &[&str], code: &str) {
    let Some(row) = t.row(key) else { return };
    let Some(unit) = row.cells.get(col) else { return };
    if !unit.is_empty() && !units.contains(&unit.as_str()) {
        warn(
            c,
            row.line,
            code,
            format!(
                "{key} '{unit}' at Ns {col} is outside the EC-Lab {release} choices ({}); check the imported unit",
                units.join(", ")
            ),
        );
    }
}

/// Limits and recording conditions are enabled independently in each MB column.
fn check_slots(c: &mut Checks, t: &Technique, col: usize, size: usize, kind: &str, native: Option<&str>) {
    let count_key = format!("{kind}_nb");
    let Some(count) = natural(c, t, &count_key, col) else { return };
    if count > 3 {
        report(c, line_of(t, &count_key), "MB-SLOTS", format!("{count_key} exceeds three at Ns {col}"));
        return;
    }
    let count: usize = count.digits().parse().expect("at most three");
    for slot in 1..=count {
        let stem = format!("{kind}{slot}");
        if let Some(ty) = required_cell(c, t, &format!("{stem}_type"), col)
            && ["Time", "Ewe", "I"].contains(&ty)
        {
            let unit_key = format!("{stem}_value_unit");
            quantity(c, t, &format!("{stem}_value"), &unit_key, col, kind == "lim" && ty == "Time");
            if let Some(release) = native
                && kind == "lim"
                && ty == "Time"
            {
                check_native_unit(c, release, t, &unit_key, col, &["d", "h", "mn", "s", "ms"], "MB-TIME-UNIT");
            }
        }
        if kind == "lim" {
            let action = required_cell(c, t, &format!("{stem}_action"), col);
            if action.is_some_and(|a| a.eq_ignore_ascii_case("goto sequence")) {
                sequence_target(c, t, &format!("{stem}_seq"), col, size, false, false);
            }
        }
    }
}

/// CC-CV current, transition potential and CV cutoff belong to the same MB column.
fn check_cc_cv(c: &mut Checks, t: &Technique, col: usize) {
    match required_cell(c, t, "Apply I/C", col) {
        Some("I") => {
            number_cell(c, t, "ctrl1_val", col, false);
            required_unit(c, t, "ctrl1_val_unit", col, "MB-UNIT", is_current_unit);
        }
        Some("C / N") | Some("C x N") => number_cell(c, t, "N", col, true),
        Some(_) => report(c, line_of(t, "Apply I/C"), "MB-BASIS", format!("expected I, C / N or C x N at Ns {col}")),
        None => {}
    }
    number_cell(c, t, "ctrl2_val", col, false);
    required_unit(c, t, "ctrl2_val_unit", col, "MB-UNIT", |u| ["V", "mV"].contains(&u));
    if let Some(cutoff) = required_cell(c, t, "ctrl3_val", col)
        && !decimal_sign(cutoff).is_some_and(|s| s >= 0)
    {
        report(
            c,
            line_of(t, "ctrl3_val"),
            "MPS-QUANTITY",
            format!("expected a nonnegative cutoff current at Ns {col}"),
        );
    }
    required_unit(c, t, "ctrl3_val_unit", col, "MB-UNIT", is_current_unit);
}

fn check_columns(c: &mut Checks, t: &Technique, size: usize, native: Option<&str>, limit: Option<&DeviceProfile>) {
    for col in 0..size {
        match required_cell(c, t, "ctrl_type", col) {
            Some("Loop") => {
                natural(c, t, "ctrl_repeat", col);
                sequence_target(c, t, "ctrl_seq", col, size, true, false);
            }
            Some("CC-CV") => check_cc_cv(c, t, col),
            Some("CV") => quantity(c, t, "ctrl1_val", "ctrl1_val_unit", col, false),
            Some("CC") => {
                // In C-rate mode the current is defined relative to capacity.
                if required_cell(c, t, "Apply I/C", col) == Some("I") {
                    quantity(c, t, "ctrl1_val", "ctrl1_val_unit", col, false);
                }
            }
            Some("PEIS") => {
                quantity(c, t, "ctrl1_val", "ctrl1_val_unit", col, false);
                for idx in [2, 3] {
                    let key = format!("ctrl{idx}_val");
                    let unit_key = format!("{key}_unit");
                    quantity(c, t, &key, &unit_key, col, true);
                    if let Some(release) = native {
                        check_native_unit(
                            c,
                            release,
                            t,
                            &unit_key,
                            col,
                            &["MHz", "kHz", "Hz", "mHz", "uHz"],
                            "MB-PEIS-FREQ-UNIT",
                        );
                    }
                    check_eis_ceiling(c, limit, t, &key, &unit_key, col);
                }
            }
            // Rest has no control value. Limits and records are checked below for every mode.
            Some("Rest") | None => {}
            Some(other) => uncovered(
                c,
                line_of(t, "ctrl_type"),
                "COVERAGE-MB-MODE",
                format!("control values of {other} are not checked at Ns {col}"),
            ),
        }
        check_slots(c, t, col, size, "lim", native);
        check_slots(c, t, col, size, "rec", native);
    }
}

/// `native`: the release, when its native checks apply. `limit`: the declared device's limits.
pub fn check_modulo_bat(c: &mut Checks, t: &Technique, native: Option<&str>, limit: Option<&DeviceProfile>) {
    // Each MB parameter identifies one row across all sequences.
    let mut seen: HashSet<&str> = HashSet::new();
    for row in &t.rows {
        if seen.contains(row.key.as_str()) && row.key != "Ns" {
            report(c, row.line, "MB-DUPLICATE", format!("duplicate MB row {}", row.key));
        }
        seen.insert(&row.key);
    }
    if let Some(size) = t.sequence_count() {
        check_columns(c, t, size, native, limit);
    } else {
        report(c, t.line, "MB-NS", "Modulo Bat without Ns must have a single column of parameters");
    }
}
