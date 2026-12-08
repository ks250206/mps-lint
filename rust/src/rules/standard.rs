//! Port of `MpsLint/Rules/Standard.lean`.

use super::device::{DeviceProfile, check_eis_ceiling};
use super::fields::{
    Checks, duration, is_current_unit, line_of, natural, number_cell, quantity, report, required_cell, required_unit,
    uncovered, warn,
};
use super::sequences::sequence_target;
use crate::model::{Row, Technique};
use crate::text::{decimal_sign, duration_is_zero};

const PEIS: &str = "Potentio Electrochemical Impedance Spectroscopy";
const GEIS: &str = "Galvano Electrochemical Impedance Spectroscopy";
const GCPL: &str = "Galvanostatic Cycling with Potential Limitation";

/// In absolute-current mode the sign is stored in Is itself. Each BCD leg has
/// its own Set I/C row; the separate sign selector applies to capacity rates.
fn bcd_direction(c: &mut Checks, t: &Technique, basis: &Row, leg: usize, col: usize) -> Option<(i32, usize)> {
    match basis.cells.get(col).map(String::as_str) {
        Some("I") => {
            let key = format!("Is{leg}");
            let value = required_cell(c, t, &key, col);
            required_unit(c, t, &format!("unit {key}"), col, "BCD-UNIT", is_current_unit);
            let value = value?;
            let line = line_of(t, &key);
            if let Some(sign) = decimal_sign(value)
                && sign != 0
            {
                return Some((sign, line));
            }
            report(c, line, "BCD-CURRENT", format!("{key} needs a nonzero signed current (column {})", col + 1));
        }
        Some("C x N") | Some("C / N") => {
            number_cell(c, t, &format!("N{leg}"), col, true);
            let key = format!("I{leg} sign");
            let sign = required_cell(c, t, &key, col)?;
            let line = line_of(t, &key);
            if sign == "> 0" {
                return Some((1, line));
            }
            if sign == "< 0" {
                return Some((-1, line));
            }
            report(c, line, "BCD-DIRECTION", format!("{key} needs > 0 or < 0 (column {})", col + 1));
        }
        _ => report(c, basis.line, "BCD-BASIS", format!("invalid Set I/C for leg {leg} (column {})", col + 1)),
    }
    None
}

fn check_bcd_directions(c: &mut Checks, t: &Technique, col: usize) {
    let bases: Vec<&Row> = t.rows.iter().filter(|r| r.key == "Set I/C").collect();
    let [first, second] = bases.as_slice() else {
        report(c, t.line, "BCD-BASIS", "expected a Set I/C row for each of the two BCD legs");
        return;
    };
    let a = bcd_direction(c, t, first, 1, col);
    let b = bcd_direction(c, t, second, 2, col);
    if let Some((first_sign, _)) = a
        && let Some((second_sign, line)) = b
        && first_sign == second_sign
    {
        report(
            c,
            line,
            "BCD-DIRECTION",
            format!("the two BCD currents must have opposite directions (column {})", col + 1),
        );
    }
}

fn check_gcpl_rest_interval(c: &mut Checks, release: &str, t: &Technique, col: usize) {
    let rest_only = t.cell("Set I/C", col) == Some("I")
        && t.cell("Is", col).and_then(decimal_sign) == Some(0)
        && t.cell("t1 (h:m:s)", col).and_then(duration_is_zero) == Some(true)
        && t.cell("tM (h:m:s)", col).and_then(duration_is_zero) == Some(true)
        && t.cell("tR (h:m:s)", col).and_then(duration_is_zero) == Some(false);
    if !rest_only {
        return;
    }
    if let Some(row) = t.row("dt1 (s)")
        && row.cells.get(col).and_then(|v| decimal_sign(v)).is_some_and(|s| s != 0)
    {
        warn(
            c,
            row.line,
            "GCPL-REST-INTERVAL",
            format!("EC-Lab {release} saves dt1 (s) as 0 for this rest-only step at Ns {col}"),
        );
    }
}

fn check_eis_column(c: &mut Checks, native: Option<&str>, limit: Option<&DeviceProfile>, t: &Technique, col: usize) {
    for key in ["fi", "ff"] {
        let unit_key = format!("unit {key}");
        number_cell(c, t, key, col, true);
        if let Some(unit) = required_cell(c, t, &unit_key, col)
            && !["Hz", "kHz", "MHz", "GHz", "mHz", "\u{b5}Hz", "\u{3bc}Hz", "uHz", "nHz"].contains(&unit)
        {
            report(
                c,
                line_of(t, &unit_key),
                "EIS-UNIT",
                format!("expected a frequency unit for {key} (column {})", col + 1),
            );
        }
        check_eis_ceiling(c, limit, t, key, &unit_key, col);
    }
    if !(native.is_some() && t.name == PEIS && t.cell("Mode", col) == Some("Single sine")) {
        return;
    }
    let Some(row) = t.row("Va (mV)") else { return };
    let Some(value) = row.cells.get(col) else { return };
    if !value.is_empty() && decimal_sign(value).is_none() {
        warn(c, row.line, "PEIS-AMPLITUDE", format!("nonnumeric Va (mV) '{value}' cannot be preserved at Ns {col}"));
    }
}

/// Column rules by exact technique name. None means only the shared structure is checked.
#[derive(Clone, Copy)]
enum ColumnRule {
    OpenCircuitVoltage,
    BatteryCapacity,
    Sweep,
    Gcpl,
    Chronopotentiometry,
    Chronoamperometry,
    ExternalApplication,
    Eis,
}

fn column_rule(name: &str) -> Option<ColumnRule> {
    Some(match name {
        "Open Circuit Voltage" => ColumnRule::OpenCircuitVoltage,
        "Battery Capacity Determination" => ColumnRule::BatteryCapacity,
        "Tafel Plot" | "Cyclic Voltammetry" | "Linear Sweep Voltammetry" => ColumnRule::Sweep,
        GCPL => ColumnRule::Gcpl,
        "Chronopotentiometry" => ColumnRule::Chronopotentiometry,
        "Chronoamperometry / Chronocoulometry" => ColumnRule::Chronoamperometry,
        "External Application" => ColumnRule::ExternalApplication,
        PEIS | GEIS => ColumnRule::Eis,
        _ => return None,
    })
}

fn apply_rule(
    c: &mut Checks,
    rule: ColumnRule,
    native: Option<&str>,
    limit: Option<&DeviceProfile>,
    t: &Technique,
    col: usize,
) {
    match rule {
        ColumnRule::OpenCircuitVoltage => duration(c, t, "tR (h:m:s)", col),
        ColumnRule::BatteryCapacity => {
            duration(c, t, "t1 (h:m:s)", col);
            for key in ["EM1 (V)", "EM2 (V)"] {
                number_cell(c, t, key, col, false);
            }
            check_bcd_directions(c, t, col);
        }
        ColumnRule::Sweep => quantity(c, t, "dE/dt", "dE/dt unit", col, true),
        ColumnRule::Gcpl => {
            duration(c, t, "t1 (h:m:s)", col);
            number_cell(c, t, "EM (V)", col, false);
            if let Some(value) = required_cell(c, t, "EL (V)", col)
                && value != "pass"
            {
                number_cell(c, t, "EL (V)", col, false);
            }
            if let Some(release) = native {
                check_gcpl_rest_interval(c, release, t, col);
            }
        }
        ColumnRule::Chronopotentiometry => duration(c, t, "ts (h:m:s)", col),
        ColumnRule::Chronoamperometry => duration(c, t, "ti (h:m:s)", col),
        ColumnRule::ExternalApplication => {
            required_cell(c, t, "App Name", col);
        }
        ColumnRule::Eis => check_eis_column(c, native, limit, t, col),
    }
}

/// `native`: the release, when its native checks apply. `limit`: the declared device's limits.
pub fn check_standard(c: &mut Checks, t: &Technique, size: usize, native: Option<&str>, limit: Option<&DeviceProfile>) {
    let Some(rule) = column_rule(&t.name) else {
        uncovered(
            c,
            t.line,
            "COVERAGE-TECHNIQUE",
            format!("no rules specific to {}; only the shared structure was checked", t.name),
        );
        return;
    };
    for col in 0..size {
        apply_rule(c, rule, native, limit, t, col);
    }
    let cycle_techniques = [GCPL, "Chronopotentiometry", "Chronoamperometry / Chronocoulometry", PEIS, GEIS];
    if cycle_techniques.contains(&t.name.as_str()) && (t.row("goto Ns'").is_some() || t.row("nc cycles").is_some()) {
        // A single-sequence export can omit the Ns row. Inactive branches retain saved values.
        for col in 0..size {
            if let Some(count) = natural(c, t, "nc cycles", col)
                && count > 0
            {
                sequence_target(c, t, "goto Ns'", col, size, false, t.name == GCPL);
            }
        }
    }
}
