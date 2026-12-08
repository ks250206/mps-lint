//! Counterpart of `Main.lean`: the `mps-lint` command line.

use std::fs::{self, File};
use std::io::{self, BufWriter, IsTerminal, Read, Write};
use std::process::ExitCode;

use mps_lint::{Document, Severity, lint, parse, release};

const USAGE: &str = "Usage: mps-lint [--summary] [--strict] [--assume-ec-lab=11.50|11.62|11.72] [--] FILE.mps ...";

/// Lean's stdout is block-buffered when redirected and line-buffered on a terminal;
/// its stderr is unbuffered, so each diagnostic line is written at once.
fn stdout_writer() -> Box<dyn Write> {
    let stdout = io::stdout();
    if stdout.is_terminal() { Box::new(stdout) } else { Box::new(BufWriter::new(stdout)) }
}

fn eprint_line(line: &str) {
    let mut buf = String::with_capacity(line.len() + 1);
    buf.push_str(line);
    buf.push('\n');
    let _ = io::stderr().write_all(buf.as_bytes());
}

fn summary(out: &mut dyn Write, path: &str, doc: &Document) {
    for t in &doc.techniques {
        let n = t.number.as_ref().map_or("?".to_string(), |n| n.to_string());
        let detail = match t.sequence_count() {
            Some(1) => ", 1 sequence".to_string(),
            Some(s) => format!(", {s} sequences"),
            None => String::new(),
        };
        let _ = writeln!(out, "{path}:{}: technique {n}: {}{detail}", t.line, t.name);
        if t.name == "Modulo Bat"
            && let Some(modes) = t.row("ctrl_type")
        {
            for (i, mode) in modes.cells.iter().enumerate() {
                let _ = writeln!(out, "  Ns {i}: {mode}");
            }
        }
    }
}

/// How the Lean runtime classifies an errno (`IO.Error` constructor) and the libuv text it shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ErrorKind {
    AlreadyExists,
    Interrupted,
    InvalidArgument,
    NoFileOrDirectory,
    PermissionDenied,
    ResourceExhausted,
    InappropriateType,
    NoSuchThing,
    HardwareFault,
    ResourceBusy,
    UnsupportedOperation,
    TimeExpired,
    Other,
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
mod errno {
    pub const EAGAIN: i32 = 35;
    pub const ELOOP: i32 = 62;
    pub const ENAMETOOLONG: i32 = 63;
    pub const ETIMEDOUT: i32 = 60;
    pub const EOVERFLOW: i32 = 84;
    pub const EILSEQ: i32 = 92;
}

#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd"
)))]
mod errno {
    pub const EAGAIN: i32 = 11;
    pub const ELOOP: i32 = 40;
    pub const ENAMETOOLONG: i32 = 36;
    pub const ETIMEDOUT: i32 = 110;
    pub const EOVERFLOW: i32 = 75;
    pub const EILSEQ: i32 = 84;
}

/// The errno values reading a file can produce. Verified against the Lean binary for ENOENT,
/// EACCES, ENOTDIR, EISDIR, ELOOP and ENAMETOOLONG; the others follow the Lean runtime's table.
fn classify(code: i32) -> Option<(ErrorKind, &'static str)> {
    use ErrorKind::*;
    Some(match code {
        1 => (PermissionDenied, "operation not permitted"),
        2 => (NoFileOrDirectory, "no such file or directory"),
        4 => (Interrupted, "interrupted system call"),
        5 => (HardwareFault, "i/o error"),
        6 => (NoSuchThing, "no such device or address"),
        7 => (ResourceExhausted, "argument list too long"),
        9 => (InvalidArgument, "bad file descriptor"),
        12 => (Other, "not enough memory"),
        13 => (PermissionDenied, "permission denied"),
        14 => (Other, "bad address in system call argument"),
        16 => (ResourceBusy, "resource busy or locked"),
        17 => (AlreadyExists, "file already exists"),
        19 => (UnsupportedOperation, "no such device"),
        20 => (InappropriateType, "not a directory"),
        21 => (InappropriateType, "illegal operation on a directory"),
        22 => (InvalidArgument, "invalid argument"),
        23 => (ResourceExhausted, "file table overflow"),
        24 => (ResourceExhausted, "too many open files"),
        26 => (ResourceBusy, "text file is busy"),
        27 => (Other, "file too large"),
        28 => (ResourceExhausted, "no space left on device"),
        30 => (PermissionDenied, "read-only file system"),
        31 => (ResourceExhausted, "too many links"),
        c if c == errno::EAGAIN => (ResourceExhausted, "resource temporarily unavailable"),
        c if c == errno::ELOOP => (InvalidArgument, "too many symbolic links encountered"),
        c if c == errno::ENAMETOOLONG => (InvalidArgument, "name too long"),
        c if c == errno::ETIMEDOUT => (TimeExpired, "connection timed out"),
        c if c == errno::EOVERFLOW => (Other, "value too large for defined data type"),
        c if c == errno::EILSEQ => (InvalidArgument, "illegal byte sequence"),
        _ => return None,
    })
}

/// The errno a C runtime reports for an OS error code. Elsewhere `std` gives the errno itself.
#[cfg(not(windows))]
fn errno_of(code: i32) -> i32 {
    code
}

/// The errno a C runtime reports for an OS error code. On Windows `std` gives the Windows error code,
/// which the Microsoft C runtime maps to an errno (`_dosmaperr`): opening a directory, for example, gives
/// ERROR_ACCESS_DENIED and so EACCES.
#[cfg(windows)]
fn errno_of(code: i32) -> i32 {
    match code {
        2 | 3 | 15 | 18 | 53 | 67 | 161 | 206 => 2,                    // ENOENT
        4 => 24,                                                       // EMFILE
        5 | 16 | 19..=36 | 65 | 82 | 83 | 108 | 132 | 158 | 167 => 13, // EACCES
        6 | 114 | 130 => 9,                                            // EBADF
        7..=9 | 1816 => 12,                                            // ENOMEM
        10 => 7,                                                       // E2BIG
        11 | 188..=202 => 8,                                           // ENOEXEC
        17 => 18,                                                      // EXDEV
        80 | 183 => 17,                                                // EEXIST
        89 | 164 | 215 => 11,                                          // EAGAIN
        109 => 32,                                                     // EPIPE
        112 => 28,                                                     // ENOSPC
        128 | 129 => 10,                                               // ECHILD
        145 => 41,                                                     // ENOTEMPTY
        _ => 22,                                                       // EINVAL
    }
}

/// `IO.Error.toString` for an error the Lean runtime raised with or without a file name.
fn io_error_text(err: &io::Error, file: Option<&str>) -> String {
    use ErrorKind::*;
    let Some(code) = err.raw_os_error().map(errno_of) else { return err.to_string() };
    let Some((kind, details)) = classify(code) else { return err.to_string() };
    let with_file = |gist: &str, details: Option<&str>| {
        let details = details.map_or(String::new(), |d| format!(", {d}"));
        match file {
            Some(file) => format!("{gist} (error code: {code}{details})\n  file: {file}"),
            None => format!("{gist} (error code: {code}{details})"),
        }
    };
    let other = |gist: &str, details: Option<&str>| {
        let details = details.map_or(String::new(), |d| format!(", {d}"));
        format!("{gist} (error code: {code}{details})")
    };
    match kind {
        AlreadyExists => with_file("already exists", Some(details)),
        Interrupted => with_file("interrupted system call", Some(details)),
        InvalidArgument => with_file("invalid argument", Some(details)),
        NoFileOrDirectory => with_file("no such file or directory", None),
        PermissionDenied => with_file(details, None),
        ResourceExhausted => with_file("resource exhausted", Some(details)),
        InappropriateType => with_file("inappropriate type", Some(details)),
        NoSuchThing => with_file("no such thing", Some(details)),
        HardwareFault => other("hardware fault", None),
        ResourceBusy => other("resource busy", Some(details)),
        UnsupportedOperation => other("unsupported operation", Some(details)),
        TimeExpired => other("time expired", Some(details)),
        Other => other(details, None),
    }
}

/// `IO.FS.readBinFile`: metadata and open errors name the file, read errors do not.
fn read_bin_file(path: &str) -> Result<Vec<u8>, String> {
    let size = fs::metadata(path).map_err(|e| io_error_text(&e, Some(path)))?.len();
    let mut file = File::open(path).map_err(|e| io_error_text(&e, Some(path)))?;
    let mut bytes = Vec::with_capacity(usize::try_from(size).unwrap_or(0));
    file.read_to_end(&mut bytes).map_err(|e| io_error_text(&e, None))?;
    Ok(bytes)
}

fn run(args: &[String]) -> u8 {
    let mut files = Vec::new();
    let mut show_summary = false;
    let mut strict = false;
    let mut assume = None;
    let mut options = true;
    for arg in args {
        let arg = arg.as_str();
        if options && arg == "--" {
            options = false;
        } else if options && arg == "--summary" {
            show_summary = true;
        } else if options && arg == "--strict" {
            strict = true;
        } else if options && arg == "--assume-ec-lab=11.50" {
            assume = Some((11, 50));
        } else if options && arg == "--assume-ec-lab=11.62" {
            assume = Some((11, 62));
        } else if options && arg == "--assume-ec-lab=11.72" {
            assume = Some((11, 72));
        } else if options && (arg == "--help" || arg == "-h") {
            let mut out = io::stdout();
            let _ = writeln!(out, "{USAGE}");
            let _ = out.flush();
            return 0;
        } else if options && arg.starts_with('-') {
            eprint_line(USAGE);
            return 2;
        } else {
            files.push(arg);
        }
    }
    if files.is_empty() {
        eprint_line(USAGE);
        return 2;
    }
    let mut out = stdout_writer();
    let mut status = 0;
    for path in files {
        match read_bin_file(path) {
            Ok(bytes) => {
                let doc = parse(&bytes, assume.map(|(major, minor)| release(major, minor)));
                if show_summary {
                    summary(&mut *out, path, &doc);
                }
                let ds = lint(&doc);
                for d in &ds {
                    let tag = if d.severity == Severity::Warning { "warning: " } else { "" };
                    eprint_line(&format!("{path}:{}: {tag}{}: {}", d.line, d.code, d.message));
                }
                if ds.iter().any(|d| strict || d.severity == Severity::Error) {
                    status = status.max(1);
                }
            }
            Err(message) => {
                eprint_line(&format!("{path}: {message}"));
                status = 2;
            }
        }
    }
    let _ = out.flush();
    status
}

fn main() -> ExitCode {
    // The Lean runtime replaces invalid UTF-8 in arguments with U+FFFD and uses the result as the path.
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    ExitCode::from(run(&args))
}
