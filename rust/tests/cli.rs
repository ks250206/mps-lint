//! The command line of `Main.lean`: where each kind of output goes and the exit codes.
//! `scripts/parity.py` compares this binary with the Lean build over many more inputs.

mod support;

use std::process::{Command, Output};

use support::fixture_path;

const USAGE: &str = "Usage: mps-lint [--summary] [--strict] [--assume-ec-lab=11.50|11.62|11.72] [--] FILE.mps ...\n";

fn mps_lint(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mps-lint")).args(args).output().expect("run mps-lint")
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("UTF-8 output")
}

#[test]
fn usage_and_bad_arguments() {
    for (args, code, stdout, stderr) in [
        (&["--help"][..], 0, USAGE, ""),
        (&["-h", "--bogus"][..], 0, USAGE, ""),
        (&[][..], 2, "", USAGE),
        (&["--summary"][..], 2, "", USAGE),
        (&["--bogus", "--help"][..], 2, "", USAGE),
        (&["-"][..], 2, "", USAGE),
        (&["--assume-ec-lab=11.40", "x.mps"][..], 2, "", USAGE),
    ] {
        let out = mps_lint(args);
        assert_eq!(out.status.code(), Some(code), "{args:?}");
        assert_eq!(text(&out.stdout), stdout, "{args:?}");
        assert_eq!(text(&out.stderr), stderr, "{args:?}");
    }
}

#[test]
fn unreadable_files() {
    // A missing folder is ERROR_PATH_NOT_FOUND on Windows and ENOENT elsewhere; both read the same.
    let out = mps_lint(&["--", "missing.mps", "--summary", "missing-folder/x.mps"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        text(&out.stderr),
        "missing.mps: no such file or directory (error code: 2)\n  file: missing.mps\n\
         --summary: no such file or directory (error code: 2)\n  file: --summary\n\
         missing-folder/x.mps: no such file or directory (error code: 2)\n  file: missing-folder/x.mps\n"
    );
    // Unix opens a directory and fails to read it; Windows refuses to open it. Both report the same line.
    let dir = env!("CARGO_MANIFEST_DIR");
    let out = mps_lint(&[dir]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        text(&out.stderr),
        format!("{dir}: inappropriate type (error code: 21, illegal operation on a directory)\n")
    );
}

#[test]
fn diagnostics_summary_and_strict() {
    let linked = fixture_path("linked");
    let linked = linked.to_str().unwrap();
    let out = mps_lint(&["--summary", linked]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stderr).is_empty());
    let summary = text(&out.stdout);
    assert!(summary.contains(&format!("{linked}:")));
    assert!(summary.contains(": technique 12: Modulo Bat, 2 sequences\n  Ns 0: CC-CV\n  Ns 1: PEIS\n"), "{summary}");
    assert!(summary.ends_with(": technique 13: Loop\n"), "{summary}");

    // A file whose only diagnostic is a warning passes unless --strict is given.
    let unversioned = std::env::temp_dir().join(format!("mps-lint-cli-{}.mps", std::process::id()));
    let src = std::fs::read_to_string(linked).unwrap().replace("EC-LAB for windows v11.62 (software)", "");
    std::fs::write(&unversioned, src).unwrap();
    let path = unversioned.to_str().unwrap();
    let out = mps_lint(&[path]);
    assert_eq!(out.status.code(), Some(0));
    let stderr = text(&out.stderr).to_string();
    assert!(stderr.starts_with(&format!("{path}:")) && stderr.contains(": warning: COVERAGE-LAYOUT: "), "{stderr}");
    assert_eq!(mps_lint(&["--strict", path]).status.code(), Some(1));
    assert_eq!(mps_lint(&["--assume-ec-lab=11.62", "--strict", path]).status.code(), Some(0));
    let out = mps_lint(&["--assume-ec-lab=11.50", path]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out.stderr));
    assert!(text(&out.stderr).contains(": MB-LAYOUT: EC-Lab 11.50 expects "));
    std::fs::remove_file(&unversioned).unwrap();
}
