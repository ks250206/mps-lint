//! Counterpart of `MpsLintTests/Coverage.lean`.

mod support;

use mps_lint::{Document, Severity, release};
use support::*;

#[track_caller]
fn expect_warnings(name: &str, src: &str, codes: &[&str]) {
    check_warnings(name, &parse_str(src), codes);
}

#[test]
fn technique_coverage() {
    expect_warnings(
        "technique with rules",
        &synthetic_file("Open Circuit Voltage", &[row("tR (h:m:s)", &["0:00:01"])]),
        &[],
    );
    let extra_row =
        synthetic_file("Open Circuit Voltage", &[row("tR (h:m:s)", &["0:00:01"]), row("extra parameter", &["value"])]);
    expect_warnings("extra row in known technique", &extra_row, &[]);
    check_codes("extra row in known technique", &extra_row, &[]);
    let unknown = synthetic_file("Synthetic", &[row("Ns", &["0", "1"]), row("value", &["1"])]);
    expect_warnings("unknown technique", &unknown, &["COVERAGE-TECHNIQUE"]);
    check_codes("unknown technique keeps structural checks", &unknown, &["MPS-WIDTH"]);
    let variant = synthetic_file("Galvanostatic Cycling with Potential Limitation 2", &[row("EM (V)", &["abc"])]);
    expect_warnings("GCPL variant is not GCPL", &variant, &["COVERAGE-TECHNIQUE"]);
    check_codes("GCPL variant values are not interpreted", &variant, &[]);
    for name in ["Loop", "Wait", "CCCV cycling", "Modular Galvano", "Modular Potentio"] {
        expect_warnings(name, &synthetic_file(name, &[row("Ns", &["0"]), row("value", &["1"])]), &[]);
    }
}

fn gcpl() -> String {
    synthetic_file(
        "Galvanostatic Cycling with Potential Limitation",
        &[
            row("t1 (h:m:s)", &["0:00:01"]),
            row("EM (V)", &["4.1"]),
            row("EL (V)", &["pass"]),
            row("dxM", &["0"]),
            row("delta SoC (%)", &["pass"]),
            row("tR (h:m:s)", &["0:00:00"]),
        ],
    )
}

#[test]
fn layout_coverage() {
    let gcpl = gcpl();
    expect_warnings("unversioned EC-Lab layout", &gcpl, &["COVERAGE-LAYOUT"]);
    // The assumed release replaces the coverage warning with its native checks: this partial GCPL lacks
    // native rows, and its Ns 0 has a duration that EC-Lab sets to 0.
    check_warnings("assumed EC-Lab layout", &parse_assuming(&gcpl, 11, 50), &["NATIVE-ROWS", "GCPL-NS0"]);
    for version in ["11.50", "11.62.9", "11.72.4"] {
        expect_warnings(
            &format!("EC-Lab {version} layout"),
            &ec_lab_version(version, &gcpl),
            &["NATIVE-ROWS", "GCPL-NS0"],
        );
    }
    let no_dxm = gcpl.replace(&(row("dxM", &["0"]) + "\r\n"), "");
    let constructed = Document {
        techniques: parse_str(&no_dxm).techniques,
        ec_lab_release: Some(release(11, 50)),
        ..Document::default()
    };
    assert_eq!(codes_of(Severity::Error, &constructed), ["GCPL-LAYOUT"], "explicit release on a constructed document");
    let unsupported = ec_lab_version("11.70", &gcpl);
    expect_warnings("unsupported EC-Lab release", &unsupported, &["COVERAGE-LAYOUT"]);
    let missing_soc = unsupported.replace(&(row("delta SoC (%)", &["pass"]) + "\r\n"), "");
    check_codes("unsupported release skips row order", &missing_soc, &[]);
    let bt_lab = gcpl.replace("EC-LAB SETTING FILE", "BT-LAB SETTING FILE");
    expect_warnings("BT-Lab layout", &bt_lab, &["COVERAGE-LAYOUT"]);
    expect_warnings("invalid header reports no layout coverage", &gcpl.replace("EC-LAB SETTING FILE", "other"), &[]);
    expect_warnings(
        "layout coverage only for versioned techniques",
        &synthetic_file("Open Circuit Voltage", &[row("tR (h:m:s)", &["0:00:01"])]),
        &[],
    );
}

#[test]
fn mode_coverage() {
    let mb = |modes: &[&str]| {
        ec_lab_version(
            "11.50",
            &synthetic_file(
                "Modulo Bat",
                &[
                    row("Ns", &["0", "1"]),
                    row("ctrl_type", modes),
                    row("lim_nb", &["0", "0"]),
                    row("rec_nb", &["0", "0"]),
                ],
            ),
        )
    };
    expect_warnings("MB rest", &mb(&["Rest", "Rest"]), &[]);
    check_codes("MB rest", &mb(&["Rest", "Rest"]), &[]);
    expect_warnings("MB modes without rules", &mb(&["CP", "CR"]), &["COVERAGE-MB-MODE", "COVERAGE-MB-MODE"]);
    check_codes("MB modes without rules", &mb(&["Rest", "CP"]), &[]);
}
