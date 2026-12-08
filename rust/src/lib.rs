//! The Rust implementation of `mps-lint`, a linter for BioLogic EC-Lab and BT-Lab `.mps` settings files.
//!
//! The same checks are implemented in Lean 4 in the repository root, and the two are kept identical:
//! every module here matches one Lean file, and `scripts/parity.py` checks that both binaries print
//! byte-identical output. When a rule changes, change both.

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
