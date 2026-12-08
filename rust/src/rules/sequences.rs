//! Counterpart of `MpsLint/Rules/Sequences.lean`.

use super::fields::{Checks, line_of, natural, report};
use crate::model::Technique;
use crate::text::to_nat;

pub fn sequence_target(
    c: &mut Checks,
    t: &Technique,
    key: &str,
    col: usize,
    size: usize,
    backward: bool,
    allow_stop: bool,
) {
    let Some(dest) = natural(c, t, key, col) else { return };
    if allow_stop && dest == 9999 {
        return;
    }
    if dest >= size || (backward && dest >= col) {
        report(c, line_of(t, key), "MPS-SEQ-TARGET", format!("invalid {key} target for Ns {col}"));
    }
}

pub fn check_sequence_table(c: &mut Checks, t: &Technique) {
    let Some(header) = t.row("Ns") else { return };
    if header.cells.is_empty() {
        report(c, header.line, "MPS-NS", "empty sequence table");
    }
    for (i, cell) in header.cells.iter().enumerate() {
        if to_nat(cell).is_none_or(|n| n != i) {
            report(c, header.line, "MPS-NS", format!("expected Ns {i} in column {}", i + 1));
        }
    }
    for row in &t.rows {
        if row.key == "Ns" && row.line != header.line {
            report(c, row.line, "MPS-NS", "duplicate sequence header");
        }
        if row.cells.len() != header.cells.len() {
            report(
                c,
                row.line,
                "MPS-WIDTH",
                format!("{} has {} columns, expected {}", row.key, row.cells.len(), header.cells.len()),
            );
        }
    }
}
