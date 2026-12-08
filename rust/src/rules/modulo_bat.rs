//! Counterpart of `MpsLint/Rules/ModuloBat.lean`.

use std::collections::HashSet;

use super::device::{DeviceProfile, check_eis_ceiling};
use super::fields::{
    CURRENT_REFERENCES, Checks, POTENTIAL_REFERENCES, check_reference, check_three_decimals, is_current_unit, line_of,
    natural, number_cell, quantity, report, required_cell, required_unit, uncovered, warn,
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

/// Limit types EC-Lab 11.72.4 kept as written. It saved Q as |Q| and an unknown type as Time.
const LIMIT_TYPES: [&str; 8] = ["Time", "Ewe", "Ece", "Ewe-Ece", "I", "|I|", "|Q|", "Power"];

/// Limit actions EC-Lab 11.72.4 kept. It saved Stop experiment and Stop technique as Stop, and
/// End technique, End experiment, Next technique and unknown names as Next sequence.
const LIMIT_ACTIONS: [&str; 3] = ["Next sequence", "Goto sequence", "Stop"];

/// Control types EC-Lab 11.72.4 kept. It saved CA, OCV, CC-CV-CV and unknown names as CC.
const CONTROL_TYPES: [&str; 9] = ["CC", "CV", "CC-CV", "Rest", "CP", "CR", "PEIS", "GEIS", "Loop"];

/// Recording types EC-Lab 11.72.4 kept. It saved an unknown name as Time.
const RECORD_TYPES: [&str; 2] = ["Time", "Ewe"];

fn is_charge_unit(s: &str) -> bool {
    ["A.h", "mA.h", "uA.h", "\u{b5}A.h", "\u{3bc}A.h", "nA.h", "C", "mC", "uC", "\u{b5}C", "\u{3bc}C"].contains(&s)
}

fn is_potential_unit(s: &str) -> bool {
    ["V", "mV"].contains(&s)
}

/// A description for messages and the units it accepts.
type UnitFamily = (&'static str, fn(&str) -> bool);

/// Units of the quantity a limit or record type measures, with an example for messages. EC-Lab 11.72.4
/// kept the number and replaced a unit of another quantity: V on |I| became mA, mAh on |Q| became mA.h.
fn unit_family(ty: &str) -> Option<UnitFamily> {
    match ty {
        "Ewe" | "Ece" | "Ewe-Ece" => Some(("V or mV", is_potential_unit)),
        "I" | "|I|" => Some(("a current unit such as mA", is_current_unit)),
        "|Q|" => Some(("a charge unit such as mA.h", is_charge_unit)),
        _ => None,
    }
}

/// The checks of one active limit or record slot that hold only for a native release.
fn check_native_slot(c: &mut Checks, release: &str, t: &Technique, col: usize, kind: &str, stem: &str, ty: &str) {
    let line = line_of(t, &format!("{stem}_type"));
    if kind == "lim" && ty == "Q" {
        warn(c, line, "MB-LIMIT-TYPE", format!("EC-Lab {release} saves limit type Q as |Q| at Ns {col}"));
    } else if kind == "lim" && !LIMIT_TYPES.contains(&ty) {
        uncovered(
            c,
            line,
            "COVERAGE-MB-LIMIT",
            format!(
                "limit type '{ty}' at Ns {col} is not one EC-Lab {release} kept in probes ({}); it saved unknown types as Time",
                LIMIT_TYPES.join(", ")
            ),
        );
    } else if kind == "rec" && !RECORD_TYPES.contains(&ty) {
        if LIMIT_TYPES.contains(&ty) || ty == "Q" {
            uncovered(
                c,
                line,
                "COVERAGE-MB-RECORD",
                format!(
                    "record type '{ty}' at Ns {col} is not one EC-Lab {release} kept in probes ({})",
                    RECORD_TYPES.join(", ")
                ),
            );
        } else {
            warn(c, line, "MB-RECORD-TYPE", format!("EC-Lab {release} saves record type '{ty}' as Time at Ns {col}"));
        }
    }
    if let Some((expected, accepts)) = unit_family(ty)
        && let Some(unit_row) = t.row(&format!("{stem}_value_unit"))
        && let Some(unit) = unit_row.cells.get(col)
        && !(unit.is_empty() || accepts(unit))
    {
        let slot = if kind == "lim" { "limit" } else { "record" };
        warn(
            c,
            unit_row.line,
            "MB-LIMIT-UNIT",
            format!(
                "EC-Lab {release} keeps the number and replaces unit '{unit}' of the {ty} {slot} at Ns {col}; write {expected}"
            ),
        );
    }
    check_three_decimals(c, release, t, &format!("{stem}_value"), col);
    if kind == "lim"
        && let Some(comp_row) = t.row(&format!("{stem}_comp"))
        && let Some(comp) = comp_row.cells.get(col)
    {
        if ty == "Time" {
            if comp != ">" {
                report(
                    c,
                    comp_row.line,
                    "MB-TIME-COMP",
                    format!(
                        "EC-Lab {release} rejects comparison '{comp}' on a Time limit at Ns {col}: only '>' is allowed with time limits"
                    ),
                );
            }
        } else if !(comp == "<" || comp == ">") {
            warn(
                c,
                comp_row.line,
                "MB-COMP",
                format!(
                    "EC-Lab {release} saves comparison '{comp}' of the {ty} limit at Ns {col} as '<'; write < or >"
                ),
            );
        }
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
        if let Some(ty) = required_cell(c, t, &format!("{stem}_type"), col) {
            if let Some(release) = native {
                check_native_slot(c, release, t, col, kind, &stem, ty);
            }
            if ["Time", "Ewe", "Ece", "Ewe-Ece", "I", "|I|"].contains(&ty) {
                let unit_key = format!("{stem}_value_unit");
                quantity(c, t, &format!("{stem}_value"), &unit_key, col, kind == "lim" && ty == "Time");
                if let Some(release) = native
                    && kind == "lim"
                    && ty == "Time"
                {
                    check_native_unit(c, release, t, &unit_key, col, &["d", "h", "mn", "s", "ms"], "MB-TIME-UNIT");
                }
            }
        }
        if kind == "lim" {
            let action_key = format!("{stem}_action");
            let action = required_cell(c, t, &action_key, col);
            if let Some(release) = native
                && let Some(name) = action
                && !(LIMIT_ACTIONS.contains(&name) || name == "Stop experiment" || name == "Stop technique")
            {
                warn(
                    c,
                    line_of(t, &action_key),
                    "MB-ACTION",
                    format!(
                        "EC-Lab {release} saves limit action '{name}' as Next sequence at Ns {col}; use Next sequence, Goto sequence or Stop"
                    ),
                );
            }
            if action.is_some_and(|a| a.eq_ignore_ascii_case("goto sequence")) {
                sequence_target(c, t, &format!("{stem}_seq"), col, size, false, false);
            }
        }
    }
}

/// EC-Lab takes an MB current's direction from charge/discharge: it re-saved -0.100 mA with Discharge as
/// 0.100 mA and kept -0.200 mA with Charge, whose direction is then ambiguous.
fn check_current_sign(c: &mut Checks, t: &Technique, col: usize, native: Option<&str>) {
    let Some(release) = native else { return };
    if t.cell("Apply I/C", col) != Some("I") {
        return;
    }
    let Some(row) = t.row("ctrl1_val") else { return };
    if row.cells.get(col).and_then(|v| decimal_sign(v)) == Some(-1) {
        warn(
            c,
            row.line,
            "MB-SIGN",
            format!(
                "EC-Lab {release} takes the current direction from charge/discharge; write a positive ctrl1_val at Ns {col} and select Charge or Discharge"
            ),
        );
    }
}

/// EC-Lab 11.50 saved a charge/discharge other than Charge or Discharge (`charge`, `Plating`) as Discharge.
fn check_direction(c: &mut Checks, t: &Technique, col: usize, native: Option<&str>) {
    let Some(release) = native else { return };
    let Some(row) = t.row("charge/discharge") else { return };
    let Some(value) = row.cells.get(col) else { return };
    if !(value == "Charge" || value == "Discharge") {
        warn(
            c,
            row.line,
            "MB-DIRECTION",
            format!(
                "EC-Lab {release} saves charge/discharge '{value}' at Ns {col} as Discharge; write Charge or Discharge"
            ),
        );
    }
}

/// EC-Lab 11.72.4 filled a blank CC `ctrl1_val_vs` with <None> in some sequences and Ictrl in others,
/// and noted for every Ictrl it loaded "it will not be possible to apply I vs. Ictrl on line N". It
/// kept an explicit <None> without a note. It saved a blank CV `ctrl1_val_vs` as Eoc.
fn check_control_reference(c: &mut Checks, t: &Technique, col: usize, mode: &str, native: Option<&str>) {
    let Some(release) = native else { return };
    let Some(row) = t.row("ctrl1_val_vs") else { return };
    let value = row.cells.get(col).map_or("", String::as_str);
    let place = format!("MB ctrl1_val_vs (Ns {col})");
    if mode == "CC" {
        if value.is_empty() {
            warn(
                c,
                row.line,
                "MB-CC-REFERENCE",
                format!(
                    "EC-Lab {release} fills a blank CC ctrl1_val_vs at Ns {col} with <None> or Ictrl depending on the sequence; write <None> for an absolute current"
                ),
            );
        } else if value == "Ictrl" {
            warn(
                c,
                row.line,
                "MB-CC-REFERENCE",
                format!(
                    "EC-Lab {release} notes that it cannot apply I vs. Ictrl at Ns {col}; write <None> for an absolute current"
                ),
            );
        } else {
            check_reference(c, release, row.line, &place, value, &CURRENT_REFERENCES);
        }
    } else if mode == "CV" {
        if value.is_empty() {
            warn(
                c,
                row.line,
                "VS-REFERENCE",
                format!(
                    "EC-Lab {release} saves a blank CV ctrl1_val_vs at Ns {col} as Eoc; write Ref for a potential against the reference electrode or Eoc for one against the rest potential"
                ),
            );
        } else {
            check_reference(c, release, row.line, &place, value, &POTENTIAL_REFERENCES);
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
            Some("CC-CV") => {
                check_cc_cv(c, t, col);
                check_current_sign(c, t, col, native);
                check_direction(c, t, col, native);
            }
            Some("CV") => {
                quantity(c, t, "ctrl1_val", "ctrl1_val_unit", col, false);
                check_control_reference(c, t, col, "CV", native);
            }
            Some("CC") => {
                // In C-rate mode the current is defined relative to capacity.
                // EC-Lab 11.50 saved an unknown current unit (`xA`) as mA and kept the number.
                if required_cell(c, t, "Apply I/C", col) == Some("I") {
                    number_cell(c, t, "ctrl1_val", col, false);
                    required_unit(c, t, "ctrl1_val_unit", col, "MB-UNIT", is_current_unit);
                }
                check_current_sign(c, t, col, native);
                check_direction(c, t, col, native);
                check_control_reference(c, t, col, "CC", native);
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
            Some(other) => match native {
                Some(release) if !CONTROL_TYPES.contains(&other) => warn(
                    c,
                    line_of(t, "ctrl_type"),
                    "MB-MODE",
                    format!(
                        "EC-Lab {release} saves control type '{other}' as CC at Ns {col}; it kept {}",
                        CONTROL_TYPES.join(", ")
                    ),
                ),
                _ => uncovered(
                    c,
                    line_of(t, "ctrl_type"),
                    "COVERAGE-MB-MODE",
                    format!("control values of {other} are not checked at Ns {col}"),
                ),
            },
        }
        if let Some(release) = native {
            for key in ["ctrl1_val", "ctrl2_val", "ctrl3_val"] {
                check_three_decimals(c, release, t, key, col);
            }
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
