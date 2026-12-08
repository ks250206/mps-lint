//! Counterpart of `MpsLintTests/Dataset.lean`.

mod support;

use mps_lint::{Document, Technique, lint, parse};
use support::*;

fn read_fixture(stem: &str) -> Document {
    let path = fixture_path(stem);
    let doc = parse(&std::fs::read(&path).expect("fixture"), None);
    let diagnostics = lint(&doc);
    assert!(diagnostics.is_empty(), "{}: {diagnostics:?}", path.display());
    doc
}

fn params(t: &Technique) -> Vec<(&str, &Vec<String>)> {
    t.rows.iter().map(|r| (r.key.as_str(), &r.cells)).collect()
}

#[test]
fn dataset() {
    let singles = ["ocv", "ca", "cp", "cv", "lsv", "peis", "geis", "bcd", "gcpl", "mg", "mp", "mb"];
    let linked = read_fixture("linked");
    assert_eq!(linked.techniques.len(), singles.len() + 1, "linked fixture: expected 13 techniques");
    for (index, stem) in singles.iter().enumerate() {
        let doc = read_fixture(stem);
        assert_eq!(doc.techniques.len(), 1, "{stem}: expected one technique");
        let one = &doc.techniques[0];
        let part = &linked.techniques[index];
        assert!(
            one.name == part.name && params(one) == params(part),
            "{stem}: standalone settings differ from linked technique {}",
            index + 1
        );
    }
    let lp = linked.techniques.last().unwrap();
    assert!(
        linked.techniques[11].name == "Modulo Bat"
            && lp.name == "Loop"
            && lp.row("goto Ne").map(|r| &r.cells[..]) == Some(&["12".to_string()][..])
            && lp.row("nt times").map(|r| &r.cells[..]) == Some(&["1".to_string()][..]),
        "linked fixture: expected Loop to return to MB once"
    );
}
