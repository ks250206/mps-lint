//! Counterpart of `MpsLint/Model.lean`.

use crate::text::Nat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    /// A coverage gap or a setting that may change when EC-Lab imports the file.
    Warning,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub line: usize,
    pub code: String,
    pub message: String,
    pub severity: Severity,
}

impl Diagnostic {
    pub fn new(line: usize, code: &str, message: impl Into<String>, severity: Severity) -> Diagnostic {
        Diagnostic { line, code: code.to_string(), message: message.into(), severity }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub line: usize,
    pub key: String,
    pub cells: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Technique {
    pub line: usize,
    pub number: Option<Nat>,
    pub name: String,
    pub rows: Vec<Row>,
}

impl Technique {
    /// The first row with this key.
    pub fn row(&self, key: &str) -> Option<&Row> {
        self.rows.iter().find(|r| r.key == key)
    }

    pub fn cell(&self, key: &str, col: usize) -> Option<&str> {
        self.row(key).and_then(|r| r.cells.get(col)).map(String::as_str)
    }

    /// Infer Ns 0 only for a known sequence table with one cell per parameter row.
    pub fn sequence_count(&self) -> Option<usize> {
        if let Some(ns) = self.row("Ns") {
            return Some(ns.cells.len());
        }
        if has_fixed_width_sequences(&self.name)
            && !self.rows.is_empty()
            && self.rows.iter().all(|r| r.cells.len() == 1)
        {
            Some(1)
        } else {
            None
        }
    }
}

pub fn is_modular_control(name: &str) -> bool {
    name == "Modular Galvano" || name == "Modular Potentio"
}

pub fn has_fixed_width_sequences(name: &str) -> bool {
    name == "Modulo Bat" || is_modular_control(name)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Software {
    EcLab,
    BtLab,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub techniques: Vec<Technique>,
    pub diagnostics: Vec<Diagnostic>,
    pub ec_lab_release: Option<(Nat, Nat)>,
    pub software: Software,
    /// The header's `Device :` value, e.g. VMP-300 or VMP3.
    pub device: Option<String>,
}

impl Default for Document {
    fn default() -> Document {
        Document {
            techniques: Vec::new(),
            diagnostics: Vec::new(),
            ec_lab_release: None,
            software: Software::EcLab,
            device: None,
        }
    }
}

/// EC-Lab releases whose saving was checked against native round-trips: 11.50, 11.62.9 and 11.72.4
/// kept or corrected the same mutated cells (11.50 in its own row layout).
pub const NATIVE_RELEASES: [(usize, usize); 3] = [(11, 50), (11, 62), (11, 72)];

/// Whether a release pair is one of the listed `(major, minor)` releases.
pub fn release_in(release: &(Nat, Nat), list: &[(usize, usize)]) -> bool {
    list.iter().any(|&(major, minor)| release.0 == major && release.1 == minor)
}

impl Document {
    /// The release as "11.62" when the native checks of that release apply to the document.
    pub fn native_release(&self) -> Option<String> {
        if self.software != Software::EcLab {
            return None;
        }
        let release = self.ec_lab_release.as_ref()?;
        if !release_in(release, &NATIVE_RELEASES) {
            return None;
        }
        Some(format!("{}.{}", release.0, release.1))
    }
}
