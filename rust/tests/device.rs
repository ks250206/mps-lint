//! Counterpart of `MpsLintTests/Device.lean`: device limits as EC-Lab 11.50, 11.62.9 and 11.72.4 applied
//! them to virtual instruments. A VMP3 lowered EIS frequencies given above 1 MHz to 1 MHz in all
//! three; a VMP-300 lowered those above 7 MHz to 7 MHz in 11.50 and 11.62.9 and kept them in 11.72.4.

mod support;

use mps_lint::Severity;
use support::*;

fn as_vmp3(src: &str) -> String {
    src.replace("Device : VMP-300", "Device : VMP3")
}

/// The fixtures were saved by 11.62; the same file as another release wrote it.
fn saved_by(version: &str, src: &str) -> String {
    src.replace("EC-LAB for windows v11.62 (software)", &format!("EC-LAB for windows v{version} (software)"))
}

#[test]
fn eis_ceiling() {
    let peis = fixture("peis");
    assert_eq!(parse_str(&peis).device.as_deref(), Some("VMP-300"), "fixture device");
    let fi =
        |value: &str, unit: &str| changed(&changed(&peis, "fi", &["100.000"], &[value]), "unit fi", &["kHz"], &[unit]);
    for (value, unit) in [
        ("1.000", "MHz"),
        ("1000.000", "kHz"),
        ("1000000", "Hz"),
        ("1e6", "Hz"),
        ("0,001", "GHz"),
        ("100.000", "kHz"),
        ("0.9999999", "MHz"),
    ] {
        assert_eq!(
            warnings(&as_vmp3(&fi(value, unit))),
            Vec::<String>::new(),
            "VMP3 fi {value} {unit} is within 1 MHz"
        );
    }
    for (value, unit) in [
        ("1.500", "MHz"),
        ("7.000", "MHz"),
        ("10.000", "MHz"),
        ("1001.000", "kHz"),
        ("1.0000001", "MHz"),
        ("1e+7", "Hz"),
        ("0.0015", "GHz"),
        ("2,0", "MHz"),
    ] {
        assert_eq!(warnings(&as_vmp3(&fi(value, unit))), ["EIS-FREQ-MAX"], "VMP3 fi {value} {unit} exceeds 1 MHz");
    }
    assert!(warnings(&fi("1.500", "MHz")).is_empty(), "the 1 MHz ceiling applies to the VMP3 only");
    for (value, unit) in [("7.000", "MHz"), ("7000.000", "kHz"), ("7e6", "Hz"), ("6.9999999", "MHz"), ("0,007", "GHz")]
    {
        assert!(warnings(&fi(value, unit)).is_empty(), "VMP-300 fi {value} {unit} is within 7 MHz");
    }
    for (value, unit) in
        [("7.500", "MHz"), ("10.000", "MHz"), ("7.0000001", "MHz"), ("7001", "kHz"), ("8e6", "Hz"), ("70", "MHz")]
    {
        assert_eq!(warnings(&fi(value, unit)), ["EIS-FREQ-MAX"], "VMP-300 fi {value} {unit} exceeds 7 MHz in 11.62");
    }
    assert_eq!(warnings(&saved_by("11.50", &fi("7.500", "MHz"))), ["EIS-FREQ-MAX"], "VMP-300 7 MHz in 11.50");
    for value in ["7.500", "10.000"] {
        assert!(warnings(&saved_by("11.72.4", &fi(value, "MHz"))).is_empty(), "11.72.4 kept VMP-300 fi {value} MHz");
    }
    assert!(
        warnings(&saved_by("11.40", &fi("10.000", "MHz"))).is_empty(),
        "releases not probed have no VMP-300 ceiling"
    );
    assert_eq!(
        warnings(&saved_by("11.72.4", &as_vmp3(&fi("1.500", "MHz")))),
        ["EIS-FREQ-MAX"],
        "the VMP3 ceiling holds in 11.72"
    );
    assert!(
        warnings(&fi("7.500", "MHz").replace("Device : VMP-300", "Device : VMP-3e")).is_empty(),
        "other models are not assumed to share the VMP3 ceiling"
    );
    assert!(warnings(&as_vmp3(&fi("abc", "MHz"))).is_empty(), "an unreadable frequency is left to MPS-QUANTITY");
    assert!(
        codes_of(Severity::Error, &parse_str(&as_vmp3(&fi("1.500", "MHz")))).is_empty(),
        "the ceiling is a warning"
    );
    let ff = changed(&changed(&peis, "ff", &["1.000"], &["1.500"]), "unit ff", &["Hz"], &["MHz"]);
    assert_eq!(warnings(&as_vmp3(&ff)), ["EIS-FREQ-MAX"], "VMP3 final frequency");

    let geis = fixture("geis");
    let geis_fi = changed(&changed(&geis, "fi", &["10.000"], &["1.500"]), "unit fi", &["kHz"], &["MHz"]);
    assert_eq!(warnings(&as_vmp3(&geis_fi)), ["EIS-FREQ-MAX"], "VMP3 GEIS initial frequency");
    let geis_fast = changed(&changed(&geis, "fi", &["10.000"], &["7.500"]), "unit fi", &["kHz"], &["MHz"]);
    assert_eq!(warnings(&geis_fast), ["EIS-FREQ-MAX"], "VMP-300 GEIS 7.5 MHz in 11.62");
    assert!(warnings(&saved_by("11.72.4", &geis_fast)).is_empty(), "VMP-300 GEIS 7.5 MHz in 11.72");

    let mb = fixture("mb");
    let start = changed(
        &changed(&mb, "ctrl2_val", &["3.600", "100.000"], &["3.600", "1.500"]),
        "ctrl2_val_unit",
        &["V", "kHz"],
        &["V", "MHz"],
    );
    assert_eq!(warnings(&as_vmp3(&start)), ["EIS-FREQ-MAX"], "VMP3 MB PEIS initial frequency");
    assert!(warnings(&start).is_empty(), "VMP-300 MB PEIS initial frequency");
    let fast = changed(
        &changed(&mb, "ctrl2_val", &["3.600", "100.000"], &["3.600", "7.500"]),
        "ctrl2_val_unit",
        &["V", "kHz"],
        &["V", "MHz"],
    );
    assert_eq!(warnings(&fast), ["EIS-FREQ-MAX"], "VMP-300 MB PEIS 7.5 MHz in 11.62");
    assert!(warnings(&saved_by("11.72.4", &fast)).is_empty(), "VMP-300 MB PEIS 7.5 MHz in 11.72");
    let stop = changed(
        &changed(&mb, "ctrl3_val", &["0.020", "1.000"], &["0.020", "2.000"]),
        "ctrl3_val_unit",
        &["mA", "Hz"],
        &["mA", "MHz"],
    );
    assert_eq!(warnings(&as_vmp3(&stop)), ["EIS-FREQ-MAX"], "VMP3 MB PEIS final frequency");
    let cccv = changed(&mb, "ctrl2_val", &["3.600", "100.000"], &["3600.000", "100.000"]);
    assert!(warnings(&as_vmp3(&cccv)).is_empty(), "CC-CV columns hold no frequency");
}

/// EC-Lab 11.72.4 replaced a bandwidth above 7 (VMP3) or 9 (VMP-300) with that maximum,
/// and the VMP3's missing 100 nA and 10 nA ranges with 10 mA.
#[test]
fn bandwidth_and_ranges() {
    let cp = fixture("cp");
    let bandwidth = |n: &str| changed(&cp, "Bandwidth", &["5"], &[n]);
    assert!(warnings(&as_vmp3(&bandwidth("7"))).is_empty(), "VMP3 bandwidth 7");
    for n in ["8", "9", "10"] {
        assert_eq!(warnings(&as_vmp3(&bandwidth(n))), ["DEVICE-BANDWIDTH"], "VMP3 bandwidth {n}");
    }
    for n in ["8", "9"] {
        assert!(warnings(&bandwidth(n)).is_empty(), "VMP-300 bandwidth {n}");
    }
    assert_eq!(warnings(&bandwidth("10")), ["DEVICE-BANDWIDTH"], "VMP-300 bandwidth 10");
    assert!(
        warnings(&bandwidth("10").replace("Device : VMP-300", "Device : SP-300")).is_empty(),
        "devices without a profile"
    );
    let range = |r: &str| changed(&cp, "I Range", &["1 mA"], &[r]);
    for r in ["100 nA", "10 nA"] {
        assert_eq!(warnings(&as_vmp3(&range(r))), ["DEVICE-I-RANGE"], "VMP3 I Range {r}");
        assert!(warnings(&range(r)).is_empty(), "VMP-300 I Range {r}");
    }
    for r in ["1 A", "100 mA", "10 uA"] {
        assert!(warnings(&as_vmp3(&range(r))).is_empty(), "VMP3 I Range {r}");
    }
    let mg = fixture("mg");
    let mg_bandwidth = changed(&mg, "Bandwidth", &["5", "5", "5"], &["5", "8", "9"]);
    assert_eq!(warnings(&as_vmp3(&mg_bandwidth)), ["DEVICE-BANDWIDTH", "DEVICE-BANDWIDTH"], "VMP3 MG columns");
    let mb = fixture("mb");
    let mb_range = changed(&mb, "I Range", &["1 mA", "1 mA"], &["1 mA", "100 nA"]);
    assert_eq!(warnings(&as_vmp3(&mb_range)), ["DEVICE-I-RANGE"], "VMP3 MB column");
}

#[test]
fn bandwidth_message_prints_the_read_number() {
    let cp = as_vmp3(&fixture("cp"));
    let src = changed(&cp, "Bandwidth", &["5"], &["0_08"]);
    let ds = mps_lint::lint(&parse_str(&src));
    let d = ds.iter().find(|d| d.code == "DEVICE-BANDWIDTH").expect("warning");
    assert_eq!(d.message, "Bandwidth 8 at Ns 0 exceeds the VMP3 maximum; EC-Lab sets it to 7");
}
