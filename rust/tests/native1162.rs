//! Port of `MpsLintTests/Native1162.lean`.

mod support;

use mps_lint::Severity;
use support::*;

#[test]
fn loop_targets() {
    let linked = fixture("linked");
    let target = |dest: &str| changed(&linked, "goto Ne", &["12"], &[dest]);
    check_codes("signed positive Loop target", &target("+12"), &[]);
    check_codes("signed out-of-range target", &target("+13"), &["MPS-TECH-TARGET"]);
    for dest in ["+", "++12", "-12", "+1.2"] {
        check_codes("malformed Loop target", &target(dest), &["MPS-INTEGER"]);
    }
    let no_version = target("+12").replace("EC-LAB for windows v11.62 (software)", "");
    assert!(codes_of(Severity::Error, &parse_assuming(&no_version, 11, 62)).is_empty(), "assumed 11.62 Loop target");
    assert_eq!(codes_of(Severity::Error, &parse_str(&no_version)), ["MPS-INTEGER"], "unversioned Loop target");
}

fn as_1172(src: &str) -> String {
    src.replace("v11.62 (software)", "v11.72 (software)")
}

#[test]
fn native_warnings() {
    let gcpl = fixture("gcpl");
    let rest = changed(&gcpl, "dt1 (s)", &["0.000", "1.000"], &["1.000", "1.000"]);
    assert_eq!(warnings(&rest), ["GCPL-REST-INTERVAL"], "rest-only recording interval");
    assert!(
        warnings(&changed(&rest, "t1 (h:m:s)", &["0:00:00.000", "0:10:00.000"], &["0:00:01.000", "0:10:00.000"]))
            .is_empty(),
        "active first phase"
    );
    assert!(warnings(&rest.replace("v11.62", "v11.50")).is_empty(), "GCPL warning is release-specific");
    assert_eq!(
        warnings(&rest.replace("EC-LAB SETTING FILE", "BT-LAB SETTING FILE")),
        ["COVERAGE-LAYOUT"],
        "GCPL native correction does not apply to BT-Lab"
    );

    let mb = fixture("mb");
    assert_eq!(
        warnings(&changed(&mb, "lim1_value_unit", &["h", "h"], &["mA", "h"])),
        ["MB-TIME-UNIT"],
        "active time limit"
    );
    assert!(
        warnings(&changed(&mb, "lim1_value_unit", &["h", "h"], &["h", "mA"])).is_empty(),
        "unused limit retains no active time setting"
    );
    for unit in ["d", "h", "mn", "s", "ms"] {
        assert!(warnings(&changed(&mb, "lim1_value_unit", &["h", "h"], &[unit, "h"])).is_empty(), "native time unit");
    }
    assert_eq!(
        warnings(&changed(&mb, "ctrl2_val_unit", &["V", "kHz"], &["V", "mA"])),
        ["MB-PEIS-FREQ-UNIT"],
        "PEIS start frequency"
    );
    assert_eq!(
        warnings(&changed(&mb, "ctrl3_val_unit", &["mA", "Hz"], &["mA", "mA"])),
        ["MB-PEIS-FREQ-UNIT"],
        "PEIS end frequency"
    );
    for unit in ["MHz", "kHz", "Hz", "mHz", "uHz"] {
        assert!(
            warnings(&changed(&mb, "ctrl2_val_unit", &["V", "kHz"], &["V", unit])).is_empty(),
            "native frequency unit"
        );
    }

    let peis = fixture("peis");
    let bad = changed(&peis, "Va (mV)", &["10.000"], &["abc"]);
    assert_eq!(warnings(&bad), ["PEIS-AMPLITUDE"], "nonnumeric single-sine amplitude");
    assert!(warnings(&bad.replace("v11.62", "v11.50")).is_empty(), "PEIS warning is release-specific");

    // EC-Lab 11.72.4 saved the same rows as 11.62.9 and kept or corrected the same mutants.
    let linked = fixture("linked");
    let target = changed(&linked, "goto Ne", &["12"], &["+12"]);
    assert!(codes_of(Severity::Error, &parse_str(&as_1172(&target))).is_empty(), "11.72 Loop target");
    assert_eq!(warnings(&as_1172(&rest)), ["GCPL-REST-INTERVAL"], "11.72 rest-only recording interval");
    assert_eq!(
        warnings(&as_1172(&changed(&mb, "lim1_value_unit", &["h", "h"], &["mA", "h"]))),
        ["MB-TIME-UNIT"],
        "11.72 active time limit"
    );
    assert_eq!(
        warnings(&as_1172(&changed(&mb, "ctrl2_val_unit", &["V", "kHz"], &["V", "mA"]))),
        ["MB-PEIS-FREQ-UNIT"],
        "11.72 PEIS start frequency"
    );
    assert_eq!(warnings(&as_1172(&bad)), ["PEIS-AMPLITUDE"], "11.72 nonnumeric single-sine amplitude");
    let assumed = bad.replace("EC-LAB for windows v11.62 (software)", "");
    assert_eq!(codes_of(Severity::Warning, &parse_assuming(&assumed, 11, 72)), ["PEIS-AMPLITUDE"], "assumed 11.72");
}
