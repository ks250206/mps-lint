//! Counterpart of `MpsLintTests/Standard.lean`.

mod support;

use support::*;

#[test]
fn durations_and_sweeps() {
    for (tech, key) in [
        ("Open Circuit Voltage", "tR (h:m:s)"),
        ("Chronopotentiometry", "ts (h:m:s)"),
        ("Chronoamperometry / Chronocoulometry", "ti (h:m:s)"),
    ] {
        let src = synthetic_file(tech, &[row(key, &["49:03:24.25"])]);
        check_codes(tech, &src, &[]);
        check_codes(tech, &changed(&src, key, &["49:03:24.25"], &["1:60:00"]), &["MPS-DURATION"]);
    }
    for tech in ["Tafel Plot", "Linear Sweep Voltammetry", "Cyclic Voltammetry"] {
        let src = synthetic_file(tech, &[row("dE/dt", &["3.75"]), row("dE/dt unit", &["mV/s"])]);
        check_codes(tech, &src, &[]);
        check_codes(tech, &changed(&src, "dE/dt", &["3.75"], &["0"]), &["MPS-QUANTITY"]);
    }
}

#[test]
fn bcd() {
    let bcd = synthetic_file(
        "Battery Capacity Determination",
        &[
            row("Set I/C", &["I"]),
            row("Is1", &["+0.2"]),
            row("unit Is1", &["mA"]),
            row("I1 sign", &["> 0"]),
            row("t1 (h:m:s)", &["02:00:00"]),
            row("EM1 (V)", &["1.75"]),
            row("EM2 (V)", &["-0.74"]),
            row("Charge/Discharge", &["1"]),
            row("Set I/C", &["I"]),
            row("Is2", &["-0.2"]),
            row("unit Is2", &["mA"]),
            row("I2 sign", &["< 0"]),
        ],
    );
    check_codes("BCD", &bcd, &[]);
    check_codes("BCD invalid potential", &changed(&bcd, "EM2 (V)", &["-0.74"], &["-x"]), &["MPS-QUANTITY"]);
    check_codes(
        "BCD two charges even with same rate checked",
        &changed(&bcd, "Is2", &["-0.2"], &["0.2"]),
        &["BCD-DIRECTION"],
    );
    check_codes("BCD two discharges", &changed(&bcd, "Is1", &["+0.2"], &["-0.3"]), &["BCD-DIRECTION"]);
    let mixed = bcd.replace(
        &format!("{}\r\n{}", row("Set I/C", &["I"]), row("Is2", &["-0.2"])),
        &format!("{}\r\n{}\r\n{}", row("Set I/C", &["C / N"]), row("N2", &["4"]), row("Is2", &["+0.2"])),
    );
    check_codes("BCD mixed bases ignore inactive stored current", &mixed, &[]);
    check_codes(
        "BCD mixed bases with same direction",
        &changed(&mixed, "I2 sign", &["< 0"], &["> 0"]),
        &["BCD-DIRECTION"],
    );
}

#[test]
fn wait() {
    let wait = format!(
        "{}\nTechnique : 2\nWait\n{}",
        synthetic_file("Open Circuit Voltage", &[row("tR (h:m:s)", &["01:03:00"])])
            .replace("techniques : 1", "techniques : 2"),
        [row("select", &["1"]), row("td (h:m:s)", &["0:01:43,25"]), row("from", &["1"]), row("tech. num.", &["1"]),]
            .join("\n")
    );
    check_codes("Wait with reference", &wait, &[]);
    check_codes("Wait future reference", &changed(&wait, "tech. num.", &["1"], &["3"]), &["MPS-TECH-TARGET"]);
    check_codes(
        "Wait duration seconds",
        &changed(&wait, "td (h:m:s)", &["0:01:43,25"], &["0:01:60"]),
        &["MPS-DURATION"],
    );
}

#[test]
fn cccv() {
    let cccv = synthetic_file(
        "CCCV cycling",
        &[
            row("Ns", &["0", "1"]),
            row("Apply", &["0", "1"]),
            row("Hold", &["0", "0"]),
            row("Rest", &["1", "0"]),
            row("Rest_Nb_L", &["1", ""]),
            row("Rest_L1_Typ", &["Time", ""]),
            row("Rest_L1_Val", &["17", ""]),
            row("Rest_L1_Unit", &["s", ""]),
            row("Rest_L1_Comp", &[">", ""]),
            row("Rest_Nb_R", &["0", ""]),
            row("App_NbL", &["", "0"]),
            row("App_Nb_R", &["", "1"]),
            row("App_R1_Typ", &["", "Ewe"]),
            row("App_R1_Val", &["", "0.19"]),
            row("App_R1_Unit", &["", "V"]),
            row("Glob_Nb_L", &["0", "0"]),
            row("go back", &["0", "1"]),
            row("nc", &["", "2"]),
            row("Ns'", &["", "0"]),
        ],
    );
    check_codes("CCCV enabled stages and return", &cccv, &[]);
    check_codes("CCCV slot cap", &changed(&cccv, "Glob_Nb_L", &["0", "0"], &["5", "0"]), &["CCCV-SLOTS"]);
    check_codes("CCCV active record", &changed(&cccv, "App_R1_Val", &["", "0.19"], &["", "x"]), &["MPS-QUANTITY"]);
    check_codes("CCCV bad sequence target", &changed(&cccv, "Ns'", &["", "0"], &["", "2"]), &["MPS-SEQ-TARGET"]);
    check_codes(
        "CCCV disabled branch",
        &changed(&changed(&cccv, "nc", &["", "2"], &["", "0"]), "Ns'", &["", "0"], &["", "22"]),
        &[],
    );
}

#[test]
fn eis_and_external_application() {
    let geis = synthetic_file(
        "Galvano Electrochemical Impedance Spectroscopy",
        &[
            row("fi", &["23"]),
            row("unit fi", &["Hz"]),
            row("ff", &["1.3"]),
            row("unit ff", &["kHz"]),
            row("goto Ns'", &["0"]),
            row("nc cycles", &["3"]),
        ],
    );
    check_codes("GEIS", &geis, &[]);
    check_codes("GEIS invalid frequency unit", &changed(&geis, "unit fi", &["Hz"], &["V"]), &["EIS-UNIT"]);
    check_codes("GEIS bad sequence target", &changed(&geis, "goto Ns'", &["0"], &["3"]), &["MPS-SEQ-TARGET"]);
    check_codes(
        "empty external application",
        &synthetic_file("External Application", &[row("App Name", &[""])]),
        &["MPS-REQUIRED"],
    );
    let peis = synthetic_file(
        "Potentio Electrochemical Impedance Spectroscopy",
        &[row("fi", &["4e-12"]), row("unit fi", &["Hz"]), row("ff", &["20"]), row("unit ff", &["kHz"])],
    );
    check_codes("ascending PEIS sweep", &peis, &[]);
    check_codes("zero frequency", &changed(&peis, "ff", &["20"], &["-0.0e5"]), &["MPS-QUANTITY"]);
}

#[test]
fn gcpl() {
    let gcpl = synthetic_file(
        "Galvanostatic Cycling with Potential Limitation",
        &[
            row("Ns", &["0", "1"]),
            row("goto Ns'", &["83", "9999"]),
            row("nc cycles", &["0", "4"]),
            row("t1 (h:m:s)", &["2:05:25", "0:00:29"]),
            row("EM (V)", &["0", "3.55"]),
            row("EL (V)", &["pass", "3.4"]),
            row("dxM", &["0", "0"]),
            row("delta SoC (%)", &["pass", "pass"]),
            row("tR (h:m:s)", &["0:01:00", "0:00:00"]),
        ],
    );
    check_codes("disabled target and GCPL stop sentinel", &gcpl, &[]);
    check_codes(
        "GCPL cannot serialize pass as EM at Ns 0",
        &changed(&gcpl, "EM (V)", &["0", "3.55"], &["pass", "3.55"]),
        &["MPS-QUANTITY"],
    );
    check_codes("GCPL invalid EL", &changed(&gcpl, "EL (V)", &["pass", "3.4"], &["pass", "typo"]), &["MPS-QUANTITY"]);
    let missing_soc = gcpl.replace(&(row("delta SoC (%)", &["pass", "pass"]) + "\r\n"), "");
    check_codes("unversioned historical GCPL layout", &missing_soc, &[]);
    for version in ["11.50", "11.62.9"] {
        check_codes("GCPL missing versioned SoC row", &ec_lab_version(version, &missing_soc), &["GCPL-LAYOUT"]);
        check_codes("GCPL versioned SoC row", &ec_lab_version(version, &gcpl), &[]);
    }
    check_codes("active GCPL target", &changed(&gcpl, "goto Ns'", &["83", "9999"], &["83", "2"]), &["MPS-SEQ-TARGET"]);
}
