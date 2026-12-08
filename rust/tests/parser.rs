//! Counterpart of `MpsLintTests/Parser.lean`.

mod support;

use mps_lint::{Severity, parse};
use support::*;

#[test]
fn parser() {
    let sample = synthetic_file("Synthetic", &[row("Ns", &["0"])]);
    check_codes("flexible newline and byte order mark", &format!("\u{FEFF}{}", sample.replace("\r\n", "\n")), &[]);
    check_codes("header count", &sample.replace("techniques : 1", "techniques : 3"), &["MPS-COUNT"]);
    check_codes("technique identifier", &sample.replace("Technique : 1", "Technique : x"), &["MPS-NUMBER"]);
    check_codes("missing name before table", &sample.replace("Synthetic\r\n", ""), &["MPS-NAME"]);
    check_codes("file signature", &sample.replace("EC-LAB SETTING FILE", "other"), &["MPS-HEADER"]);
}

#[test]
fn legacy_byte_alignment() {
    let raw = format!("{}\n{}", synthetic_file("Synthetic", &[row("Ns", &["0", "1"])]), field("unit"));
    let mut bytes = raw.into_bytes();
    bytes.push(181);
    bytes.extend(format!("A{}mA", " ".repeat(18)).as_bytes());
    let legacy = parse(&bytes, None);
    assert_eq!(legacy.techniques[0].rows[1].cells, ["\u{b5}A", "mA"], "legacy byte alignment");
    assert!(codes_of(Severity::Error, &legacy).is_empty(), "legacy byte alignment");
}

#[test]
fn long_scalar_text() {
    let desc = "synthetic text longer than a single fixed-width table cell";
    let doc = parse_str(&synthetic_file("External Application", &[field("Parameters") + desc]));
    assert_eq!(doc.techniques[0].rows[0].cells, [desc], "long scalar text");
    check_codes(
        "repeated ordinary labels",
        &synthetic_file("Synthetic", &[row("vs.", &["Ref"]), row("vs.", &["Eoc"])]),
        &[],
    );
}

#[test]
fn header_device() {
    let sample = synthetic_file("Synthetic", &[row("Ns", &["0"])]);
    let with_device = sample.replace("Technique : 1", "Device : VMP3\r\n\r\nTechnique : 1");
    assert_eq!(parse_str(&with_device).device.as_deref(), Some("VMP3"), "header device");
    assert_eq!(parse_str(&sample).device, None, "no header device");
    let device_row = synthetic_file("Synthetic", &[row("Ns", &["0"]), "Device : VMP3".to_string()]);
    assert_eq!(parse_str(&device_row).device, None, "device text inside a technique");
}
