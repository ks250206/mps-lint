//! Counterpart of `MpsLint/Rules/EcLabLayout.lean`.

use super::fields::{Checks, report, uncovered};
use crate::model::{Software, Technique, release_in};
use crate::text::Nat;

const GCPL: &str = "Galvanostatic Cycling with Potential Limitation";

fn check_row_order(c: &mut Checks, t: &Technique, start: usize, keys: &[String], code: &str, release: &str) {
    for (offset, expected) in keys.iter().enumerate() {
        let row = t.rows.get(start + offset);
        if row.map(|r| &r.key) != Some(expected) {
            let line = row.map_or(t.rows[start].line, |r| r.line);
            report(c, line, code, format!("EC-Lab {release} expects {expected} at this position in {}", t.name));
            return;
        }
    }
}

/// Exporters may save unused slots; those slots occupy positions as well.
fn check_known_layout(c: &mut Checks, t: &Technique, minor: &Nat) {
    let release = format!("11.{minor}");
    if t.name == GCPL {
        let Some(start) = t.rows.iter().position(|r| r.key == "dxM") else {
            report(c, t.line, "GCPL-LAYOUT", format!("EC-Lab {release} expects dxM before delta SoC (%)"));
            return;
        };
        let keys = ["dxM", "delta SoC (%)", "tR (h:m:s)"].map(String::from);
        check_row_order(c, t, start, &keys, "GCPL-LAYOUT", &release);
    }
    if t.name == "Modulo Bat" {
        let Some(start) = t.rows.iter().position(|r| r.key == "lim_nb") else { return };
        let extra: &[&str] = if *minor >= 62 { &["Qprev_pct"] } else { &[] };
        let mut keys = vec!["lim_nb".to_string()];
        for kind in ["lim", "rec"] {
            if kind == "rec" {
                keys.push("rec_nb".to_string());
            }
            let fields: Vec<&str> = if kind == "lim" {
                [&["type", "comp"][..], extra, &["Q", "value", "value_unit", "action", "seq"]].concat()
            } else {
                vec!["type", "value", "value_unit"]
            };
            for n in 1..4 {
                let stem = format!("{kind}{n}_");
                if t.row(&format!("{stem}type")).is_some() {
                    keys.extend(fields.iter().map(|f| format!("{stem}{f}")));
                }
            }
        }
        check_row_order(c, t, start, &keys, "MB-LAYOUT", &release);
    }
}

/// Releases with a known row layout; 11.62 and 11.72 save the same rows.
pub const LAYOUT_RELEASES: [(usize, usize); 3] = [(11, 50), (11, 62), (11, 72)];

/// Check rows whose position differs across the known EC-Lab file layouts,
/// and say so when the file's software or release has no known layout.
pub fn check_ec_lab_layout(c: &mut Checks, t: &Technique, version: Option<&(Nat, Nat)>, software: Software) {
    if !(t.name == GCPL || t.name == "Modulo Bat") {
        return;
    }
    let skip = |c: &mut Checks, reason: &str| {
        uncovered(c, t.line, "COVERAGE-LAYOUT", format!("row order of {} is not checked {reason}", t.name));
    };
    match (software, version) {
        (Software::Unknown, _) => {} // The header itself is reported.
        (Software::BtLab, _) => skip(c, "in BT-Lab files"),
        (Software::EcLab, None) => skip(c, "without an EC-Lab version; pass --assume-ec-lab=11.50, 11.62 or 11.72"),
        (Software::EcLab, Some(release)) => {
            if release_in(release, &LAYOUT_RELEASES) {
                check_known_layout(c, t, &release.1);
            } else {
                let (major, minor) = release;
                skip(c, &format!("for EC-Lab {major}.{minor}; supported releases are 11.50, 11.62 and 11.72"));
            }
        }
    }
}
