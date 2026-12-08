//! Counterpart of `MpsLintTests/Native1162.lean`.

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
    // GCPL Ns 0 runs only its rest: EC-Lab 11.72.4 set every current-step row there to 0, including an
    // active first phase, and kept dt1 in a rest-only step at Ns 1.
    let gcpl = fixture("gcpl");
    let rest = changed(&gcpl, "dt1 (s)", &["0.000", "1.000"], &["1.000", "1.000"]);
    assert_eq!(warnings(&rest), ["GCPL-NS0"], "rest-only recording interval");
    assert_eq!(
        warnings(&changed(&rest, "t1 (h:m:s)", &["0:00:00.000", "0:10:00.000"], &["0:00:01.000", "0:10:00.000"])),
        ["GCPL-NS0"],
        "active first phase"
    );
    assert_eq!(warnings(&changed(&gcpl, "Is", &["0.000", "0.100"], &["0.150", "0.100"])), ["GCPL-NS0"], "Ns 0 current");
    for (key, before, after) in [
        ("dxM", ["0.000", "0.000"], ["0.100", "0.000"]),
        ("dI/dt", ["0.000", "0.000"], ["0.010", "0.000"]),
        ("dq", ["0.000", "0.000"], ["0.010", "0.000"]),
    ] {
        assert_eq!(warnings(&changed(&gcpl, key, &before, &after)), ["GCPL-NS0"], "Ns 0 {key}");
    }
    let rest_at_1 = changed(
        &changed(
            &changed(&gcpl, "Is", &["0.000", "0.100"], &["0.000", "0.000"]),
            "t1 (h:m:s)",
            &["0:00:00.000", "0:10:00.000"],
            &["0:00:00.000", "0:00:00.000"],
        ),
        "EM (V)",
        &["0.000", "3.550"],
        &["0.000", "0.000"],
    );
    assert!(warnings(&rest_at_1).is_empty(), "rest-only step at Ns 1 keeps dt1");
    assert_eq!(warnings(&rest.replace("v11.62", "v11.50")), ["GCPL-NS0"], "11.50 rest-only recording interval");
    // A GCPL loop must return to Ns 1 or later; EC-Lab reset goto Ns' 0 with nc cycles 9 to 0 and 0.
    let gcpl_loop = |dest: &str| {
        changed(&changed(&gcpl, "goto Ns'", &["0", "0"], &["0", dest]), "nc cycles", &["0", "0"], &["0", "2"])
    };
    assert_eq!(warnings(&gcpl_loop("0")), ["GCPL-LOOP-TARGET"], "GCPL loop to Ns 0");
    assert!(warnings(&gcpl_loop("1")).is_empty(), "GCPL loop to Ns 1");
    assert_eq!(
        warnings(&changed(&gcpl, "nc cycles", &["0", "0"], &["2", "0"])),
        ["GCPL-LOOP-TARGET"],
        "GCPL loop at Ns 0"
    );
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
    // 1 of each unit, so that 1 MHz stays within the VMP-300's 7 MHz ceiling in 11.62.
    let one = changed(&mb, "ctrl2_val", &["3.600", "100.000"], &["3.600", "1.000"]);
    for unit in ["MHz", "kHz", "Hz", "mHz", "uHz"] {
        assert!(
            warnings(&changed(&one, "ctrl2_val_unit", &["V", "kHz"], &["V", unit])).is_empty(),
            "native frequency unit"
        );
    }

    let peis = fixture("peis");
    let bad = changed(&peis, "Va (mV)", &["10.000"], &["abc"]);
    assert_eq!(warnings(&bad), ["PEIS-AMPLITUDE"], "nonnumeric single-sine amplitude");
    assert_eq!(
        warnings(&bad.replace("v11.62", "v11.50")),
        ["PEIS-AMPLITUDE"],
        "11.50 nonnumeric single-sine amplitude"
    );

    // EC-Lab 11.72.4 saved the same rows as 11.62.9 and kept or corrected the same mutants.
    let linked = fixture("linked");
    let target = changed(&linked, "goto Ne", &["12"], &["+12"]);
    assert!(codes_of(Severity::Error, &parse_str(&as_1172(&target))).is_empty(), "11.72 Loop target");
    assert_eq!(warnings(&as_1172(&rest)), ["GCPL-NS0"], "11.72 rest-only recording interval");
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

/// EC-Lab 11.50 kept or corrected the same mutants of its own seed, which has no lim*_Qprev_pct rows.
#[test]
fn native_1150_seed() {
    let old = std::fs::read_to_string(dataset_path("ec-lab-11.50", "vmp300-linked.mps")).expect("11.50 seed");
    check_codes("11.50 seed", &old, &[]);
    assert!(errors(&changed(&old, "goto Ne", &["12"], &["+12"])).is_empty(), "11.50 Loop target");
    for (key, before, after, code) in [
        ("dt1 (s)", &["0.000", "1.000"][..], &["1.000", "1.000"][..], "GCPL-NS0"),
        ("Va (mV)", &["10.000"], &["abc"], "PEIS-AMPLITUDE"),
        ("lim1_value_unit", &["h", "h"], &["mA", "h"], "MB-TIME-UNIT"),
        ("ctrl2_val_unit", &["V", "kHz"], &["V", "mA"], "MB-PEIS-FREQ-UNIT"),
    ] {
        assert_eq!(warnings(&changed(&old, key, before, after)), [code], "11.50 {key}");
    }
}

/// Zero-context protocol checks, from files EC-Lab 11.72.4 imported on a VMP-300 channel.
#[test]
fn zero_context_checks() {
    // It read CV rows by label: `Reverse scan` loaded with "cannot read all parameters" and saved 0.
    let cv = fixture("cv");
    assert_eq!(warnings(&cv.replace("Reverse Scan", "Reverse scan")), ["NATIVE-ROWS"], "misspelled CV row");
    assert_eq!(warnings(&cv.replace(&(row("Step percent", &["50"]) + "\r\n"), "")), ["NATIVE-ROWS"], "missing CV row");
    assert_eq!(
        warnings(&cv.replace("v11.62", "v11.50").replace("Reverse Scan", "Reverse scan")),
        ["NATIVE-ROWS"],
        "11.50 misspelled CV row"
    );
    assert!(
        warnings(&cv.replace("Reverse Scan", "Reverse scan").replace("EC-LAB for windows v11.62 (software)", ""))
            .is_empty(),
        "row labels are checked only for a native release"
    );
    for stem in ["bcd", "ca", "cp", "cv", "gcpl", "geis", "linked", "lsv", "mb", "ocv", "peis"] {
        assert!(warnings(&fixture(stem)).is_empty(), "native rows of {stem}");
    }
    // I Range names: EC-Lab saved `100 µA` as 10 mA and kept `100 uA`.
    let mb = fixture("mb");
    assert_eq!(
        warnings(&changed(&mb, "I Range", &["1 mA", "1 mA"], &["100 \u{b5}A", "1 mA"])),
        ["DEVICE-I-RANGE"],
        "micro sign range"
    );
    assert!(warnings(&changed(&mb, "I Range", &["1 mA", "1 mA"], &["100 uA", "1 mA"])).is_empty(), "ASCII micro range");
    assert_eq!(
        warnings(&changed(&mb, "I Range", &["1 mA", "1 mA"], &["7 mA", "1 mA"])),
        ["DEVICE-I-RANGE"],
        "invented range"
    );
    // MB tokens EC-Lab replaced: actions with Next sequence, Q with |Q|, unknown modes with CC.
    let action = |name: &str| {
        warnings(&changed(&mb, "lim1_action", &["Next sequence", "Next sequence"], &[name, "Next sequence"]))
    };
    for name in ["End technique", "End experiment", "Next technique"] {
        assert_eq!(action(name), ["MB-ACTION"], "MB action {name}");
    }
    for name in ["Stop", "Stop experiment", "Goto sequence"] {
        assert!(action(name).is_empty(), "MB action {name}");
    }
    assert!(
        warnings(&changed(
            &mb,
            "lim1_action",
            &["Next sequence", "Next sequence"],
            &["Next sequence", "End technique"]
        ))
        .is_empty(),
        "inactive limit slot"
    );
    assert_eq!(warnings(&changed(&mb, "lim1_type", &["Time", "Time"], &["Q", "Time"])), ["MB-LIMIT-TYPE"], "Q limit");
    assert_eq!(
        warnings(&changed(&mb, "lim1_type", &["Time", "Time"], &["FOO", "Time"])),
        ["COVERAGE-MB-LIMIT"],
        "unknown limit"
    );
    for mode in ["CA", "OCV", "CC-CV-CV"] {
        assert_eq!(
            warnings(&changed(&mb, "ctrl_type", &["CC-CV", "PEIS"], &[mode, "PEIS"])),
            ["MB-MODE"],
            "MB mode {mode}"
        );
    }
    assert_eq!(
        warnings(&changed(&mb, "ctrl_type", &["CC-CV", "PEIS"], &["CP", "PEIS"])),
        ["COVERAGE-MB-MODE"],
        "MB mode CP"
    );
    // EC-Lab re-saved -0.100 mA with Discharge as 0.100 mA: the direction belongs to charge/discharge.
    assert_eq!(
        warnings(&changed(&mb, "ctrl1_val", &["0.200", "10.000"], &["-0.200", "10.000"])),
        ["MB-SIGN"],
        "negative MB current"
    );

    // References. EC-Lab 11.72.4 filled a blank CC ctrl1_val_vs with <None> or Ictrl and noted it could not
    // apply I vs. Ictrl; it kept <None>, saved Ref on a CC as <None>, and saved Li and a blank CV reference as Eoc.
    let cc = changed(&mb, "ctrl_type", &["CC-CV", "PEIS"], &["CC", "PEIS"]);
    let cc_vs = |vs: &str| warnings(&changed(&cc, "ctrl1_val_vs", &["", ""], &[vs, ""]));
    assert_eq!(warnings(&cc), ["MB-CC-REFERENCE"], "blank CC reference");
    assert!(cc_vs("<None>").is_empty(), "absolute CC current");
    assert_eq!(cc_vs("Ictrl"), ["MB-CC-REFERENCE"], "CC current against Ictrl");
    assert_eq!(cc_vs("Ref"), ["VS-REFERENCE"], "potential reference on a CC");
    let cvm = changed(
        &changed(&mb, "ctrl_type", &["CC-CV", "PEIS"], &["CV", "PEIS"]),
        "current/potential",
        &["current", "current"],
        &["potential", "current"],
    );
    let cv_vs = |vs: &str| warnings(&changed(&cvm, "ctrl1_val_vs", &["", ""], &[vs, ""]));
    assert_eq!(warnings(&cvm), ["VS-REFERENCE"], "blank CV reference");
    for vs in ["Ref", "Eoc", "Ectrl", "Emeas"] {
        assert!(cv_vs(vs).is_empty(), "CV against {vs}");
    }
    assert_eq!(cv_vs("Li"), ["VS-REFERENCE"], "unknown CV reference");
    let peis = fixture("peis");
    assert_eq!(warnings(&changed(&peis, "vs.", &["Eoc"], &["Li"])), ["VS-REFERENCE"], "unknown PEIS reference");
    assert!(warnings(&changed(&peis, "vs.", &["Eoc"], &["Ref"])).is_empty(), "PEIS against Ref");
    assert_eq!(warnings(&changed(&cv, "vs.", &["Eoc"], &[""])), ["VS-REFERENCE"; 4], "blank CV references");
    assert!(
        warnings(&changed(&peis, "vs.", &["Eoc"], &["Li"]).replace("EC-LAB for windows v11.62 (software)", ""))
            .is_empty(),
        "references are checked only for a native release"
    );
    // Limit and record units: EC-Lab kept the number and saved V on |I| as mA and mAh on |Q| as mA.h.
    let limit = |ty: &str, unit: &str| {
        warnings(&changed(
            &changed(&mb, "lim1_type", &["Time", "Time"], &[ty, "Time"]),
            "lim1_value_unit",
            &["h", "h"],
            &[unit, "h"],
        ))
    };
    assert_eq!(limit("|I|", "V"), ["MB-LIMIT-UNIT"], "|I| limit in V");
    assert!(limit("|I|", "mA").is_empty(), "|I| limit in mA");
    assert_eq!(limit("|Q|", "mAh"), ["MB-LIMIT-UNIT"], "|Q| limit in mAh");
    assert!(limit("|Q|", "mA.h").is_empty(), "|Q| limit in mA.h");
    assert!(limit("Ewe", "mV").is_empty(), "Ewe limit in mV");
    let record = |ty: &str, unit: &str| {
        warnings(&changed(
            &changed(&mb, "rec1_type", &["Time", "Time"], &[ty, "Time"]),
            "rec1_value_unit",
            &["s", "s"],
            &[unit, "s"],
        ))
    };
    assert_eq!(record("FOO", "s"), ["MB-RECORD-TYPE"], "unknown record type");
    assert!(record("Ewe", "mV").is_empty(), "Ewe record in mV");
    assert_eq!(record("Ewe", "mA"), ["MB-LIMIT-UNIT"], "Ewe record in mA");
    assert_eq!(record("I", "mA"), ["COVERAGE-MB-RECORD"], "untested record type");
    // EC-Lab rejected a Time limit compared with <=: "Only '>' is allowed with time limits".
    for comp in ["<=", "<"] {
        assert_eq!(
            errors(&changed(&mb, "lim1_comp", &[">", ">"], &[comp, ">"])),
            ["MB-TIME-COMP"],
            "Time limit with {comp}"
        );
    }
    assert!(errors(&changed(&mb, "lim1_comp", &[">", ">"], &[">", "<"])).is_empty(), "inactive Time limit");
    // EC-Lab 11.50 saved `=>` and `>=` on an Ewe limit as `<`, a charge/discharge of `charge` or `Plating`
    // as Discharge, and an unknown CC current unit as mA.
    let ewe = changed(
        &changed(&mb, "lim1_type", &["Time", "Time"], &["Ewe", "Time"]),
        "lim1_value_unit",
        &["h", "h"],
        &["V", "h"],
    );
    for comp in ["=>", ">="] {
        assert_eq!(
            warnings(&changed(&ewe, "lim1_comp", &[">", ">"], &[comp, ">"])),
            ["MB-COMP"],
            "Ewe limit with {comp}"
        );
    }
    assert!(warnings(&changed(&ewe, "lim1_comp", &[">", ">"], &["<", ">"])).is_empty(), "Ewe limit with <");
    for dir in ["charge", "Plating"] {
        assert_eq!(
            warnings(&changed(&mb, "charge/discharge", &["Charge", "Charge"], &[dir, "Charge"])),
            ["MB-DIRECTION"],
            "charge/discharge {dir}"
        );
    }
    assert!(
        warnings(&changed(&mb, "charge/discharge", &["Charge", "Charge"], &["Discharge", "Charge"])).is_empty(),
        "Discharge"
    );
    let absolute = changed(&cc, "ctrl1_val_vs", &["", ""], &["<None>", ""]);
    assert_eq!(
        errors(&changed(&absolute, "ctrl1_val_unit", &["mA", "mV"], &["xA", "mV"])),
        ["MB-UNIT"],
        "unknown CC current unit"
    );
    assert!(errors(&changed(&absolute, "ctrl1_val_unit", &["mA", "mV"], &["uA", "mV"])).is_empty(), "CC in uA");
    // Decimals: EC-Lab 11.50 saved MB control, limit and record values and GCPL Is with three decimals
    // (0.0785 -> 0.079, 3.6125 -> 3.612) and kept 78.5.
    let gcpl = fixture("gcpl");
    let decimals = [
        (&mb, "ctrl1_val", ["0.200", "10.000"], ["0.0785", "10.000"], "MB current decimals"),
        (&mb, "ctrl2_val", ["3.600", "100.000"], ["3.6125", "100.000"], "MB voltage decimals"),
        (&mb, "lim1_value", ["1.000", "1.000"], ["3.6125", "1.000"], "limit decimals"),
        (&mb, "rec1_value", ["1.000", "1.000"], ["0.0785", "1.000"], "record decimals"),
        (&gcpl, "Is", ["0.000", "0.100"], ["0.000", "0.0785"], "GCPL current decimals"),
    ];
    for (src, key, before, after, name) in decimals {
        assert_eq!(warnings(&changed(src, key, &before, &after)), ["DECIMALS"], "{name}");
    }
    assert!(
        warnings(&changed(&mb, "ctrl1_val", &["0.200", "10.000"], &["0.1570", "10.000"])).is_empty(),
        "trailing zeros"
    );
    assert!(
        warnings(&changed(&gcpl, "Is", &["0.000", "0.100"], &["0.000", "78.5"])).is_empty(),
        "GCPL current in a smaller unit"
    );
    assert_eq!(
        warnings(
            &changed(&mb, "ctrl1_val", &["0.200", "10.000"], &["0.0785", "10.000"])
                .replace("EC-LAB for windows v11.62 (software)", "")
        ),
        ["COVERAGE-LAYOUT"],
        "decimals are checked only for a native release"
    );
}
