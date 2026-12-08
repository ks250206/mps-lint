//! Counterpart of `MpsLintTests/ModuloBat.lean`.

mod support;

use mps_lint::{Severity, lint, release};
use support::*;

fn mb_rows() -> Vec<String> {
    vec![
        row("Ns", &["0", "1", "2"]),
        row("ctrl_type", &["CC", "Rest", "Loop"]),
        row("ctrl_seq", &["", "", "0"]),
        row("ctrl_repeat", &["", "", "7"]),
        row("lim_nb", &["2", "0", "0"]),
        row("rec_nb", &["1", "0", "0"]),
        row("lim1_type", &["Time", "", ""]),
        row("lim1_action", &["Next sequence", "", ""]),
        row("lim1_value", &["+2.5e1", "", ""]),
        row("lim1_value_unit", &["s", "", ""]),
        row("lim2_type", &["Ewe", "", ""]),
        row("lim2_action", &["Goto sequence", "", ""]),
        row("lim2_seq", &["2", "888", ""]),
        row("lim2_value", &["1,25", "", ""]),
        row("lim2_value_unit", &["V", "", ""]),
        row("rec1_type", &["Time", "", ""]),
        row("rec1_value", &["0.5", "", ""]),
        row("rec1_value_unit", &["s", "", ""]),
        row("Apply I/C", &["I", "", ""]),
        row("ctrl1_val", &["-3", "", ""]),
        row("ctrl1_val_unit", &["mA", "", ""]),
    ]
}

fn mb() -> String {
    synthetic_file("Modulo Bat", &mb_rows())
}

#[test]
fn implicit_mb() {
    let rows = vec![
        row("ctrl_type", &["Rest"]),
        row("lim_nb", &["1"]),
        row("rec_nb", &["0"]),
        row("lim1_type", &["Time"]),
        row("lim1_value", &["41"]),
        row("lim1_value_unit", &["s"]),
        row("lim1_action", &["Goto sequence"]),
        row("lim1_seq", &["0"]),
        field("unused"),
    ];
    let src = synthetic_file("Modulo Bat", &rows);
    check_codes("implicit Ns 0", &src, &[]);
    let t = &parse_str(&src).techniques[0];
    assert!(t.sequence_count() == Some(1) && t.row("Ns").is_none(), "inferred size without inventing a source row");
    let bad_target = changed(&src, "lim1_seq", &["0"], &["1"]);
    check_codes("reference outside implicit Ns 0", &bad_target, &["MPS-SEQ-TARGET"]);
    check_codes(
        "active limit rules in implicit column",
        &changed(&src, "lim1_value", &["41"], &["oops"]),
        &["MPS-QUANTITY"],
    );
    check_codes(
        "implicit column with missing required parameter",
        &synthetic_file("Modulo Bat", &[row("lim_nb", &["0"]), row("rec_nb", &["0"])]),
        &["MPS-REQUIRED"],
    );
    for extra in [row("other", &["x", "y"]), row("other", &["x", ""])] {
        check_codes("ambiguous headerless width", &format!("{src}\n{extra}"), &["MB-NS"]);
    }
    check_codes("missing Ns from a multicolumn table", &synthetic_file("Modulo Bat", &mb_rows()[1..]), &["MB-NS"]);
}

#[test]
fn cc_cv() {
    let src = synthetic_file(
        "Modulo Bat",
        &[
            row("Ns", &["0", "1"]),
            row("ctrl_type", &["CC-CV", "PEIS"]),
            row("Apply I/C", &["I", ""]),
            row("ctrl1_val", &["0.4", "7"]),
            row("ctrl1_val_unit", &["mA", "mV"]),
            row("ctrl2_val", &["3.6", "2"]),
            row("ctrl2_val_unit", &["V", "kHz"]),
            row("ctrl3_val", &["0.02", "1"]),
            row("ctrl3_val_unit", &["mA", "Hz"]),
            row("lim_nb", &["0", "0"]),
            row("rec_nb", &["0", "0"]),
        ],
    );
    check_codes("CC-CV followed by PEIS", &src, &[]);
    let cases: [(&str, [&str; 2], [&str; 2], &str); 7] = [
        ("ctrl1_val", ["0.4", "7"], ["", "7"], "MPS-REQUIRED"),
        ("ctrl1_val_unit", ["mA", "mV"], ["V", "mV"], "MB-UNIT"),
        ("ctrl2_val", ["3.6", "2"], ["oops", "2"], "MPS-QUANTITY"),
        ("ctrl2_val_unit", ["V", "kHz"], ["mA", "kHz"], "MB-UNIT"),
        ("ctrl3_val", ["0.02", "1"], ["-1", "1"], "MPS-QUANTITY"),
        ("ctrl3_val_unit", ["mA", "Hz"], ["s", "Hz"], "MB-UNIT"),
        ("Apply I/C", ["I", ""], ["unknown", ""], "MB-BASIS"),
    ];
    for (key, before, after, code) in cases {
        check_codes(key, &changed(&src, key, &before, &after), &[code]);
    }
    for basis in ["C / N", "C x N"] {
        let rate =
            changed(&changed(&src, "Apply I/C", &["I", ""], &[basis, ""]), "ctrl1_val", &["0.4", "7"], &["", "7"]);
        check_codes("capacity factor required", &rate, &["MPS-REQUIRED"]);
        check_codes("positive capacity factor", &format!("{rate}\n{}", row("N", &["1.5", ""])), &[]);
        check_codes("invalid capacity factor", &format!("{rate}\n{}", row("N", &["0", ""])), &["MPS-QUANTITY"]);
    }
}

#[test]
fn modulo_bat() {
    let mb = mb();
    check_codes("MB table including inactive target", &mb, &[]);
    for invalid in ["-1", "0.000"] {
        check_codes(
            "active MB Time limit must be positive",
            &changed(&mb, "lim1_value", &["+2.5e1", "", ""], &[invalid, "", ""]),
            &["MPS-QUANTITY"],
        );
    }
    check_codes(
        "inactive time limit can retain zero",
        &changed(&mb, "lim1_value", &["+2.5e1", "", ""], &["+2.5e1", "0", ""]),
        &[],
    );
    let native = synthetic_file(
        "Modulo Bat",
        &[
            row("ctrl_type", &["Rest"]),
            row("lim_nb", &["1"]),
            row("lim1_type", &["Time"]),
            row("lim1_comp", &[">"]),
            row("lim1_Q", &["Q limit"]),
            row("lim1_value", &["1"]),
            row("lim1_value_unit", &["h"]),
            row("lim1_action", &["Next sequence"]),
            row("lim1_seq", &["0"]),
            row("rec_nb", &["1"]),
            row("rec1_type", &["Time"]),
            row("rec1_value", &["1"]),
            row("rec1_value_unit", &["s"]),
        ],
    );
    let modern = native.replace(
        &row("lim1_Q", &["Q limit"]),
        &format!("{}\r\n{}", row("lim1_Qprev_pct", &["100"]), row("lim1_Q", &["Q limit"])),
    );
    check_codes("11.50 native MB limit order", &ec_lab_version("11.50", &native), &[]);
    check_codes("11.50 reads a shifted limit", &ec_lab_version("11.50", &modern), &["MB-LAYOUT"]);
    check_codes("11.62 needs the Qprev row", &ec_lab_version("11.62.9", &native), &["MB-LAYOUT"]);
    check_codes("11.62 native MB limit order", &ec_lab_version("11.62", &modern), &[]);
    check_codes("other releases keep general MB validation", &ec_lab_version("11.40", &modern), &[]);
    let codes_with_assumption =
        |src: &str| codes_of(Severity::Error, &mps_lint::parse(src.as_bytes(), Some(release(11, 50))));
    assert_eq!(codes_with_assumption(&modern), ["MB-LAYOUT"], "preflight unversioned EC-Lab MB as 11.50");
    assert!(codes_with_assumption(&ec_lab_version("11.62", &modern)).is_empty(), "explicit file release prevails");
    assert!(
        codes_with_assumption(&modern.replace("EC-LAB SETTING FILE", "BT-LAB SETTING FILE")).is_empty(),
        "assumed EC-Lab release applies only to EC-Lab"
    );
    check_codes(
        "active limit target",
        &changed(&mb, "lim2_seq", &["2", "888", ""], &["3", "888", ""]),
        &["MPS-SEQ-TARGET"],
    );
    check_codes(
        "MB Loop cannot target itself",
        &changed(&mb, "ctrl_seq", &["", "", "0"], &["", "", "2"]),
        &["MPS-SEQ-TARGET"],
    );
    check_codes(
        "repeat must be an integer",
        &changed(&mb, "ctrl_repeat", &["", "", "7"], &["", "", "-1"]),
        &["MPS-INTEGER"],
    );
    check_codes("slot cap", &changed(&mb, "rec_nb", &["1", "0", "0"], &["4", "0", "0"]), &["MB-SLOTS"]);
    check_codes(
        "per-column active recording",
        &changed(&mb, "rec_nb", &["1", "0", "0"], &["1", "1", "0"]),
        &["MPS-REQUIRED"],
    );
    check_codes(
        "third slot",
        &changed(&mb, "lim_nb", &["2", "0", "0"], &["3", "0", "0"]),
        &["MPS-REQUIRED", "MPS-REQUIRED"],
    );
    check_codes("bad quantity", &changed(&mb, "lim1_value", &["+2.5e1", "", ""], &["2e+", "", ""]), &["MPS-QUANTITY"]);
    check_codes("row width", &changed(&mb, "lim2_seq", &["2", "888", ""], &["2", "888"]), &["MPS-WIDTH"]);
    check_codes("sequence order", &changed(&mb, "Ns", &["0", "1", "2"], &["0", "2", "1"]), &["MPS-NS", "MPS-NS"]);
    check_codes("missing sequence row", &synthetic_file("Modulo Bat", &[]), &["MB-NS"]);
    check_codes("duplicate MB parameter", &format!("{mb}\n{}", row("rec_nb", &["1", "0", "0"])), &["MB-DUPLICATE"]);
    let linked = format!(
        "{}\nTechnique : 2\nLoop\n{}\n{}",
        mb.replace("techniques : 1", "techniques : 2"),
        row("goto Ne", &["1"]),
        row("nt times", &["4"])
    );
    check_codes("outer and inner loop", &linked, &[]);
    check_codes(
        "external loop uses 1-based technique numbers",
        &changed(&linked, "goto Ne", &["1"], &["0"]),
        &["MPS-TECH-TARGET"],
    );
    let mb_peis = synthetic_file(
        "Modulo Bat",
        &[
            row("Ns", &["0"]),
            row("ctrl_type", &["PEIS"]),
            row("ctrl1_val", &["7.5"]),
            row("ctrl1_val_unit", &["mV"]),
            row("ctrl2_val", &["4.1"]),
            row("ctrl2_val_unit", &["kHz"]),
            row("ctrl3_val", &["2.3"]),
            row("ctrl3_val_unit", &["Hz"]),
            row("lim_nb", &["0"]),
            row("rec_nb", &["0"]),
        ],
    );
    check_codes("MB PEIS", &mb_peis, &[]);
    check_codes("MB PEIS negative frequency", &changed(&mb_peis, "ctrl2_val", &["4.1"], &["-4.1"]), &["MPS-QUANTITY"]);
    let ds: Vec<_> = lint(&parse_str(&changed(&mb, "lim2_seq", &["2", "888", ""], &["9", "", ""])))
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert!(ds.len() == 1 && ds[0].line == 19, "diagnostic line for active target");
}
