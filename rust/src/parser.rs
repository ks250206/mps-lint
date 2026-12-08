//! Counterpart of `MpsLint/Parser.lean`.

use crate::model::{Diagnostic, Document, Row, Severity, Software, Technique, has_fixed_width_sequences};
use crate::text::{Nat, decode, to_nat, trim};

const FIELD_WIDTH: usize = 20;

fn error(line: usize, code: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(line, code, message, Severity::Error)
}

/// Split before decoding. A non-ASCII byte in one cell must never move the next cell.
fn lines_of(b: &[u8]) -> Vec<&[u8]> {
    let mut start = if b.starts_with(&[239, 187, 191]) { 3 } else { 0 };
    let first = start;
    let mut lines = Vec::new();
    for i in first..b.len() {
        if b[i] == b'\n' {
            let stop = if i > start && b[i - 1] == b'\r' { i - 1 } else { i };
            lines.push(&b[start..stop]);
            start = i + 1;
        }
    }
    if start < b.len() {
        lines.push(&b[start..]);
    }
    lines
}

fn directive(label: &str, s: &str) -> Option<String> {
    let suffix = s.strip_prefix(label)?;
    let arg = trim(suffix).strip_prefix(':')?;
    Some(trim(arg).to_string())
}

struct Block {
    line: usize,
    number: Option<Nat>,
    name: String,
    body: Vec<(usize, Vec<u8>)>,
}

fn software_release(s: &str) -> Option<(Nat, Nat)> {
    let suffix = s.strip_prefix("EC-LAB for windows v")?;
    let version = suffix.strip_suffix(" (software)")?;
    let parts: Vec<&str> = version.split('.').collect();
    let [major, minor, patch @ ..] = parts.as_slice() else {
        return None;
    };
    if !patch.iter().all(|part| to_nat(part).is_some()) {
        return None;
    }
    Some((to_nat(major)?, to_nat(minor)?))
}

fn field(raw: &[u8], start: usize, stop: usize) -> &[u8] {
    let stop = stop.min(raw.len());
    if start >= stop { &[] } else { &raw[start..stop] }
}

fn row_key(raw: &[u8]) -> String {
    trim(&decode(field(raw, 0, FIELD_WIDTH))).to_string()
}

fn finish_block(doc: &mut Document, b: Block) {
    if b.name.is_empty() {
        doc.diagnostics.push(error(b.line, "MPS-NAME", "missing technique name"));
    }
    let explicit_ns = b.body.iter().any(|(_, raw)| row_key(raw) == "Ns");
    let table = has_fixed_width_sequences(&b.name) || explicit_ns;
    let mut rows = Vec::with_capacity(b.body.len());
    for (line, raw) in &b.body {
        let key = row_key(raw);
        if key.is_empty() {
            doc.diagnostics.push(error(*line, "MPS-KEY", "empty parameter label"));
        }
        let mut cells = Vec::new();
        if table {
            // With one implicit sequence an unpadded, empty value is still a cell.
            if !explicit_ns && raw.len() <= FIELD_WIDTH {
                cells.push(String::new());
            }
            let mut j = FIELD_WIDTH;
            while j < raw.len() {
                cells.push(trim(&decode(field(raw, j, j + FIELD_WIDTH))).to_string());
                j += FIELD_WIDTH;
            }
        } else {
            // A scalar text field (e.g. External Application) may exceed 20 bytes.
            cells.push(trim(&decode(field(raw, FIELD_WIDTH, raw.len()))).to_string());
        }
        rows.push(Row { line: *line, key, cells });
    }
    doc.techniques.push(Technique { line: b.line, number: b.number, name: b.name, rows });
}

/// Read a settings file. `assume_ec_lab_release` applies to EC-Lab files without a version line.
pub fn parse(bytes: &[u8], assume_ec_lab_release: Option<(Nat, Nat)>) -> Document {
    let lines = lines_of(bytes);
    let header = lines.first().map(|l| decode(l));
    let is_ec_lab = header.as_deref() == Some("EC-LAB SETTING FILE");
    let software = if is_ec_lab {
        Software::EcLab
    } else if header.as_deref() == Some("BT-LAB SETTING FILE") {
        Software::BtLab
    } else {
        Software::Unknown
    };
    let mut doc = Document {
        software,
        ec_lab_release: if is_ec_lab { assume_ec_lab_release } else { None },
        ..Document::default()
    };
    if software == Software::Unknown {
        doc.diagnostics = vec![error(1, "MPS-HEADER", "expected EC-LAB SETTING FILE or BT-LAB SETTING FILE")];
    }
    let mut decl: Option<(usize, Option<Nat>)> = None;
    let mut block: Option<Block> = None;
    for (i, raw) in lines.iter().enumerate().skip(1) {
        let raw: &[u8] = raw;
        let line = i + 1;
        let decoded = decode(raw);
        let s = trim(&decoded);
        if s.is_empty() {
            continue;
        }
        if let Some(arg) = directive("Technique", s) {
            if let Some(prev) = block.take() {
                finish_block(&mut doc, prev);
            }
            let number = to_nat(&arg);
            let expected = doc.techniques.len() + 1;
            if number.as_ref().is_none_or(|n| *n != expected) {
                doc.diagnostics.push(error(line, "MPS-NUMBER", format!("expected technique number {expected}")));
            }
            block = Some(Block { line, number, name: String::new(), body: Vec::new() });
        } else if let Some(curr) = block.as_mut() {
            // A padded parameter row can be the first thing after a damaged header.
            // Keep it as a row so that the absent name is diagnosed at the header.
            let padded_field = raw.len() > FIELD_WIDTH
                && raw[FIELD_WIDTH - 2] == b' '
                && raw[FIELD_WIDTH - 1] == b' '
                && !trim(&decode(&raw[FIELD_WIDTH..])).is_empty();
            if curr.name.is_empty() && curr.body.is_empty() && !padded_field {
                curr.name = s.to_string();
            } else {
                curr.body.push((line, raw.to_vec()));
            }
        } else if let Some(arg) = directive("Number of linked techniques", s) {
            if decl.is_some() {
                doc.diagnostics.push(error(line, "MPS-COUNT", "duplicate technique count"));
            } else {
                decl = Some((line, to_nat(&arg)));
            }
        } else if let Some(device) = directive("Device", s) {
            doc.device = Some(device);
        } else if is_ec_lab && let Some(version) = software_release(s) {
            doc.ec_lab_release = Some(version);
        }
    }
    if let Some(last) = block {
        finish_block(&mut doc, last);
    }
    if doc.techniques.is_empty() {
        doc.diagnostics.push(error(1, "MPS-NONE", "no technique blocks found"));
    }
    match decl {
        None => doc.diagnostics.push(error(1, "MPS-COUNT", "missing technique count")),
        Some((line, count)) => {
            let size = doc.techniques.len();
            if count.as_ref().is_none_or(|n| *n != size) {
                doc.diagnostics.push(error(line, "MPS-COUNT", format!("expected a declared count of {size}")));
            }
        }
    }
    doc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_splitting() {
        assert_eq!(lines_of(b""), Vec::<&[u8]>::new());
        assert_eq!(lines_of(b"\xef\xbb\xbfa\r\nb\n\r\nc\r"), vec![&b"a"[..], b"b", b"", b"c\r"]);
        assert_eq!(lines_of(b"a\n\nb\n"), vec![&b"a"[..], b"", b"b"]);
    }

    #[test]
    fn release_lines() {
        let r = |s| software_release(s).map(|(a, b)| (a.to_string(), b.to_string()));
        assert_eq!(r("EC-LAB for windows v11.62 (software)"), Some(("11".into(), "62".into())));
        assert_eq!(r("EC-LAB for windows v11.050.9 (software)"), Some(("11".into(), "50".into())));
        assert_eq!(r("EC-LAB for windows v11 (software)"), None);
        assert_eq!(r("EC-LAB for windows v11.62.x (software)"), None);
    }
}
