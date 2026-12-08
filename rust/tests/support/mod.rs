//! Counterpart of `MpsLintTests/Support.lean`. All examples are constructed here from invented settings.
#![allow(dead_code)]

use std::path::PathBuf;

use mps_lint::{Document, Severity, lint, parse, release};

pub fn field(s: &str) -> String {
    format!("{s}{}", " ".repeat(20usize.saturating_sub(s.len())))
}

pub fn row(label: &str, cells: &[&str]) -> String {
    field(label) + &cells.iter().map(|c| field(c)).collect::<String>()
}

pub fn synthetic_file(name: &str, rows: &[String]) -> String {
    let mut lines: Vec<String> =
        ["EC-LAB SETTING FILE", "", "Number of linked techniques : 1", "", "Technique : 1", name]
            .map(String::from)
            .to_vec();
    lines.extend(rows.iter().cloned());
    lines.join("\r\n")
}

pub fn ec_lab_version(version: &str, src: &str) -> String {
    src.replace("Technique : 1", &format!("EC-LAB for windows v{version} (software)\r\n\r\nTechnique : 1"))
}

pub fn codes_of(severity: Severity, doc: &Document) -> Vec<String> {
    lint(doc).into_iter().filter(|d| d.severity == severity).map(|d| d.code).collect()
}

pub fn parse_str(src: &str) -> Document {
    parse(src.as_bytes(), None)
}

pub fn parse_assuming(src: &str, major: usize, minor: usize) -> Document {
    parse(src.as_bytes(), Some(release(major, minor)))
}

pub fn errors(src: &str) -> Vec<String> {
    codes_of(Severity::Error, &parse_str(src))
}

pub fn warnings(src: &str) -> Vec<String> {
    codes_of(Severity::Warning, &parse_str(src))
}

/// Error codes only; coverage warnings are checked separately.
#[track_caller]
pub fn check_codes(name: &str, src: &str, codes: &[&str]) {
    assert_eq!(errors(src), codes, "{name}");
}

#[track_caller]
pub fn check_warnings(name: &str, doc: &Document, codes: &[&str]) {
    assert_eq!(codes_of(Severity::Warning, doc), codes, "{name}: warnings");
}

pub fn changed(base: &str, key: &str, before: &[&str], after: &[&str]) -> String {
    base.replace(&row(key, before), &row(key, after))
}

/// A file under the repository's `dataset` folder.
pub fn dataset_path(folder: &str, name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("dataset").join(folder).join(name)
}

pub fn fixture_path(stem: &str) -> PathBuf {
    dataset_path("vmp300", &format!("{stem}.mps"))
}

pub fn fixture(stem: &str) -> String {
    std::fs::read_to_string(fixture_path(stem)).expect("fixture")
}
