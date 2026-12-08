//! Counterpart of `MpsLint/Rules/NativeRows.lean`.

use super::fields::{CURRENT_REFERENCES, Checks, POTENTIAL_REFERENCES, check_reference, warn};
use crate::model::Technique;

/// Row labels, in order and after an optional leading `Ns` row, of techniques whose exports in
/// dataset/vmp300 EC-Lab 11.50, 11.62.9 and 11.72.4 re-saved with the same rows. EC-Lab 11.72.4 read
/// these rows by label: a Cyclic Voltammetry file with `Reverse scan` for `Reverse Scan` loaded with the
/// note "cannot read all parameters" and saved Reverse Scan as 0. Modulo Bat saves a variable number of
/// limit and record slots and is checked by its own rules.
fn native_rows(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "Open Circuit Voltage" => {
            &["tR (h:m:s)", "dER/dt (mV/h)", "record", "dER (mV)", "dtR (s)", "E range min (V)", "E range max (V)"]
        }
        "Chronoamperometry / Chronocoulometry" => &[
            "Ei (V)",
            "vs.",
            "ti (h:m:s)",
            "Imax",
            "unit Imax",
            "Imin",
            "unit Imin",
            "dQM",
            "unit dQM",
            "record",
            "dI",
            "unit dI",
            "dQ",
            "unit dQ",
            "dt (s)",
            "dta (s)",
            "E range min (V)",
            "E range max (V)",
            "I Range",
            "I Range min",
            "I Range max",
            "I Range init",
            "Bandwidth",
            "goto Ns'",
            "nc cycles",
        ],
        "Chronopotentiometry" => &[
            "Is",
            "unit Is",
            "vs.",
            "ts (h:m:s)",
            "EM (V)",
            "dQM",
            "unit dQM",
            "record",
            "dEs (mV)",
            "dts (s)",
            "E range min (V)",
            "E range max (V)",
            "I Range",
            "Bandwidth",
            "goto Ns'",
            "nc cycles",
        ],
        "Cyclic Voltammetry" => &[
            "Ei (V)",
            "vs.",
            "dE/dt",
            "dE/dt unit",
            "E1 (V)",
            "vs.",
            "Step percent",
            "N",
            "E range min (V)",
            "E range max (V)",
            "I Range",
            "I Range min",
            "I Range max",
            "I Range init",
            "Bandwidth",
            "E2 (V)",
            "vs.",
            "nc cycles",
            "Reverse Scan",
            "Ef (V)",
            "vs.",
        ],
        "Linear Sweep Voltammetry" => &[
            "tR (h:m:s)",
            "dER/dt (mV/h)",
            "dER (mV)",
            "dtR (s)",
            "dE/dt",
            "dE/dt unit",
            "Ei (V)",
            "vs.",
            "EL (V)",
            "vs.",
            "record",
            "dI",
            "unit dI",
            "tI (s)",
            "step percent",
            "N",
            "E range min (V)",
            "E range max (V)",
            "I Range",
            "I Range min",
            "I Range max",
            "I Range init",
            "Bandwidth",
        ],
        "Potentio Electrochemical Impedance Spectroscopy" => &[
            "Mode",
            "E (V)",
            "vs.",
            "tE (h:m:s)",
            "record",
            "dI",
            "unit dI",
            "dt (s)",
            "fi",
            "unit fi",
            "ff",
            "unit ff",
            "Nd",
            "Points",
            "spacing",
            "Va (mV)",
            "pw",
            "Na",
            "corr",
            "E range min (V)",
            "E range max (V)",
            "I Range",
            "Bandwidth",
            "nc cycles",
            "goto Ns'",
            "nr cycles",
            "inc. cycle",
        ],
        "Galvano Electrochemical Impedance Spectroscopy" => &[
            "Mode",
            "Is",
            "unit Is",
            "vs.",
            "tIs (h:m:s)",
            "record",
            "dE (mV)",
            "dt (s)",
            "fi",
            "unit fi",
            "ff",
            "unit ff",
            "Nd",
            "Points",
            "spacing",
            "Ia/Va",
            "Ia",
            "unit  Ia",
            "va pourcent",
            "pw",
            "Na",
            "corr",
            "E range min (V)",
            "E range max (V)",
            "I Range",
            "Bandwidth",
            "nc cycles",
            "goto Ns'",
            "nr cycles",
            "inc. cycle",
        ],
        "Battery Capacity Determination" => &[
            "Set I/C",
            "Is1",
            "unit Is1",
            "N1",
            "I1 sign",
            "t1 (h:m:s)",
            "EM1 (V)",
            "EM1 vs.",
            "EM2 (V)",
            "EM2 vs.",
            "dE1 (mV)",
            "dt1 (s)",
            "Hold NONE/EM1/EM2",
            "tM (h:m:s)",
            "Set I limit",
            "Im",
            "unit Im",
            "Nl",
            "I Range",
            "Bandwidth",
            "E range min (V)",
            "E range max (V)",
            "tR (h:m:s)",
            "dER/dt (mV/h)",
            "dER (mV)",
            "dtR (s)",
            "Charge/Discharge",
            "Set I/C",
            "Is2",
            "unit Is2",
            "N2",
            "I2 sign",
            "t2 (h:m:s)",
            "Return Ei",
            "use C",
        ],
        "Galvanostatic Cycling with Potential Limitation" => &[
            "Set I/C",
            "Is",
            "unit Is",
            "vs.",
            "N",
            "I sign",
            "t1 (h:m:s)",
            "I Range",
            "Bandwidth",
            "dE1 (mV)",
            "dt1 (s)",
            "EM (V)",
            "tM (h:m:s)",
            "Im",
            "unit Im",
            "dI/dt",
            "dunit dI/dt",
            "E range min (V)",
            "E range max (V)",
            "dq",
            "unit dq",
            "dtq (s)",
            "dQM",
            "unit dQM",
            "dxM",
            "delta SoC (%)",
            "tR (h:m:s)",
            "dER/dt (mV/h)",
            "dER (mV)",
            "dtR (s)",
            "EL (V)",
            "goto Ns'",
            "nc cycles",
        ],
        "Loop" => &["goto Ne", "nt times"],
        _ => return None,
    })
}

/// The impedance layouts above are those of Single sine mode.
const EIS_TECHNIQUES: [&str; 2] =
    ["Potentio Electrochemical Impedance Spectroscopy", "Galvano Electrochemical Impedance Spectroscopy"];

/// Compare a technique's row labels with the native layout of `release` and report the first
/// difference. A row EC-Lab does not read leaves the dialog default in place.
pub fn check_native_rows(c: &mut Checks, t: &Technique, release: &str) {
    let Some(expected) = native_rows(&t.name) else { return };
    if EIS_TECHNIQUES.contains(&t.name.as_str()) && t.cell("Mode", 0) != Some("Single sine") {
        return;
    }
    let rows = if t.rows.first().is_some_and(|r| r.key == "Ns") { &t.rows[1..] } else { &t.rows[..] };
    let keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
    if keys == expected {
        return;
    }
    let width = keys.len().max(expected.len());
    let Some(i) = (0..width).find(|&i| keys.get(i) != expected.get(i)) else { return };
    let line = rows.get(i).map(|r| r.line).unwrap_or_else(|| rows.last().map_or(t.line, |r| r.line));
    let message = match (expected.get(i), keys.get(i)) {
        (Some(want), Some(got)) => format!(
            "EC-Lab {release} reads {} rows by label and expects '{want}' here, not '{got}'; a row it does not read keeps its default",
            t.name
        ),
        (Some(want), None) => format!(
            "EC-Lab {release} expects '{want}' and the rows after it at the end of {}; missing rows keep their defaults",
            t.name
        ),
        (None, Some(got)) => {
            format!("EC-Lab {release} saves no '{got}' row at the end of {} and does not read it", t.name)
        }
        (None, None) => String::new(),
    };
    warn(c, line, "NATIVE-ROWS", message);
}

/// Every `vs.` row of a technique names a potential or current reference. EC-Lab 11.72.4 saved a
/// PEIS `vs.` of `Li` as Eoc, and EC-Lab 11.50, 11.62.9 and 11.72.4 saved a blank Cyclic Voltammetry `vs.` as Eoc.
pub fn check_technique_references(c: &mut Checks, t: &Technique, release: &str) {
    let choices: Vec<&str> = POTENTIAL_REFERENCES.into_iter().chain(CURRENT_REFERENCES).collect();
    for row in &t.rows {
        if !(row.key == "vs." || row.key.ends_with(" vs.")) {
            continue;
        }
        for (col, value) in row.cells.iter().enumerate() {
            let place = format!("{} '{}' (column {})", t.name, row.key, col + 1);
            if value.is_empty() {
                warn(
                    c,
                    row.line,
                    "VS-REFERENCE",
                    format!(
                        "EC-Lab {release} fills the blank reference at {place} with a default such as Eoc; write Ref or Eoc for a potential, <None> for a current"
                    ),
                );
            } else {
                check_reference(c, release, row.line, &place, value, &choices);
            }
        }
    }
}
