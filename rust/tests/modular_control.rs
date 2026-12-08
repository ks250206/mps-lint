//! Counterpart of `MpsLintTests/ModularControl.lean`.

mod support;

use support::*;

#[test]
fn modular() {
    let common = vec![
        row("Ns", &["0", "1", "2"]),
        row("Mode", &["0", "1", "2"]),
        row("tR (h:m:s)", &["0:01:00", "", ""]),
        row("ts (h:m:s)", &["", "0:01:03", ""]),
        row("nc cycles", &["0", "0", "4"]),
        row("goto Ns'", &["unused", "unused", "0"]),
        row("I Range", &["Auto", "Auto", "Auto"]),
        row("Bandwidth", &["5", "5", "5"]),
    ];
    let mg = synthetic_file(
        "Modular Galvano",
        &[
            common.clone(),
            vec![
                row("Is", &["", "-0.51", ""]),
                row("unit Is", &["", "mA", ""]),
                row("Ii", &["", "", "-2.4"]),
                row("unit Ii", &["", "", "\u{b5}A"]),
                row("If", &["", "", "7.8"]),
                row("unit If", &["", "", "\u{b5}A"]),
                row("dI/dt", &["", "", "0.3"]),
                row("dunit dI/dt", &["", "", "mA/s"]),
                row("EL (V)", &["", "pass", "0.8"]),
            ],
        ]
        .concat(),
    );
    let mp = synthetic_file(
        "Modular Potentio",
        &[
            common,
            vec![
                row("Es (V)", &["", "-0.24", ""]),
                row("Imin", &["", "-2", ""]),
                row("unit Imin", &["", "\u{b5}A", ""]),
                row("Imax", &["", "p", ""]),
                row("Ei (V)", &["", "", "0"]),
                row("Ef (V)", &["", "", "-0.76"]),
                row("dE/dt", &["", "", "2.5"]),
                row("dE/dt unit", &["", "", "mV/mn"]),
            ],
        ]
        .concat(),
    );
    for src in [&mg, &mp] {
        check_codes("all modular modes", src, &[]);
        check_codes("BT-Lab modular file", &src.replace("EC-LAB SETTING FILE", "BT-LAB SETTING FILE"), &[]);
        check_codes("invalid Mode", &changed(src, "Mode", &["0", "1", "2"], &["3", "1", "2"]), &["MOD-MODE"]);
        check_codes(
            "bad OCV time",
            &changed(src, "tR (h:m:s)", &["0:01:00", "", ""], &["0:61:00", "", ""]),
            &["MPS-DURATION"],
        );
        check_codes(
            "self loop",
            &changed(src, "goto Ns'", &["unused", "unused", "0"], &["unused", "unused", "2"]),
            &["MPS-SEQ-TARGET"],
        );
        check_codes(
            "inconsistent bandwidth",
            &changed(src, "Bandwidth", &["5", "5", "5"], &["5", "5", "4"]),
            &["MOD-SHARED"],
        );
        check_codes("headerless multicolumn modular file", &src.replace(&row("Ns", &["0", "1", "2"]), ""), &["MOD-NS"]);
    }
    check_codes(
        "wrong Galvano current unit",
        &changed(&mg, "unit Is", &["", "mA", ""], &["", "mV", ""]),
        &["MOD-UNIT"],
    );
    check_codes("bad initial current", &changed(&mg, "Ii", &["", "", "-2.4"], &["", "", "broken"]), &["MPS-QUANTITY"]);
    check_codes(
        "bad voltage limit",
        &changed(&mg, "EL (V)", &["", "pass", "0.8"], &["", "pass", "x"]),
        &["MPS-QUANTITY"],
    );
    check_codes(
        "wrong Potentio rate unit",
        &changed(&mp, "dE/dt unit", &["", "", "mV/mn"], &["", "", "mA/mn"]),
        &["MOD-UNIT"],
    );
    check_codes(
        "nonpositive potential scan rate",
        &changed(&mp, "dE/dt", &["", "", "2.5"], &["", "", "0"]),
        &["MPS-QUANTITY"],
    );
    check_codes(
        "invalid Potentio setpoint",
        &changed(&mp, "Es (V)", &["", "-0.24", ""], &["", "pass", ""]),
        &["MPS-QUANTITY"],
    );
    check_codes(
        "numeric current limit needs unit",
        &changed(&mp, "Imax", &["", "p", ""], &["", "0.8", ""]),
        &["MPS-REQUIRED"],
    );
    let single = synthetic_file(
        "Modular Potentio",
        &[row("Mode", &["0"]), row("tR (h:m:s)", &["0:03:00"]), row("nc cycles", &["0"])],
    );
    check_codes("headerless scalar modular sequence", &single, &[]);
    check_codes(
        "BT header still validates body",
        &changed(&single, "Mode", &["0"], &["5"]).replace("EC-LAB SETTING FILE", "BT-LAB SETTING FILE"),
        &["MOD-MODE"],
    );
    check_codes("invalid BT header", &single.replace("EC-LAB SETTING FILE", "BT-LAB SETTING"), &["MPS-HEADER"]);
}
