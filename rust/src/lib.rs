//! Rust port of `mps-lint`, a linter for BioLogic EC-Lab and BT-Lab `.mps` settings files.
//!
//! The Lean 4 implementation in the repository root is the reference: every module here mirrors
//! one Lean file, and `scripts/parity.py` checks that both binaries print byte-identical output.

pub mod lint;
pub mod model;
pub mod parser;
pub mod rules;
pub mod text;

pub use lint::lint;
pub use model::{Diagnostic, Document, Row, Severity, Software, Technique};
pub use parser::parse;
pub use text::Nat;

/// A release pair such as `(11, 62)`, as `--assume-ec-lab` and the tests pass it.
pub fn release(major: usize, minor: usize) -> (Nat, Nat) {
    (Nat::new(major), Nat::new(minor))
}
