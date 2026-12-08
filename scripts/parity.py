#!/usr/bin/env python3
"""Compare the Lean 4 and Rust builds of mps-lint, byte for byte.

The two implementations are kept identical; neither one is the reference.

Both binaries are run with the same arguments and working directory, and their stdout,
stderr and exit code must be identical. The inputs are:

  repo      every .mps file in the repository, with each flag combination
  mutants   every mutant of dataset/catalog/*.jsonl (written by dataset/mutants.py materialize),
            as saved, with the other device (VMP-300 and VMP3 swapped), unversioned (alone and
            with --assume-ec-lab=11.50 and 11.72) and as BT-Lab
  labels    every labeled mutant of dataset/labels/*.jsonl, with the same variants
  extra     files named with --extra (read in place), with each flag combination and the same variants
  cli       flag variants, bad flags, missing files and other unreadable paths
  edge      hand-made files: empty, invalid UTF-8, missing header, damaged tables, odd numbers
  fuzz      seeded random edits of the repository files (--fuzz N, 0 to skip)

Usage: python3 scripts/parity.py [--no-build] [--fuzz N] [--seed S] [--jobs J] [--keep DIR] [--extra GLOB ...]
Exit status: 0 when every case matches, 1 on any mismatch, 2 when a build or setup step fails.
"""

import argparse
import collections
import concurrent.futures
import functools
import difflib
import glob
import json
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEAN = ROOT / ".lake" / "build" / "bin" / "mps-lint"
RUST = ROOT / "rust" / "target" / "release" / "mps-lint"
SKIP_DIRS = {".git", ".lake", "target", "node_modules", "__pycache__"}

FLAG_SETS = [
    [],
    ["--strict"],
    ["--summary"],
    ["--assume-ec-lab=11.50"],
    ["--assume-ec-lab=11.62"],
    ["--assume-ec-lab=11.72"],
    ["--summary", "--strict", "--assume-ec-lab=11.50"],
]

FIELD = 20
DIAGNOSTIC = re.compile(rb": (?:warning: )?([A-Z0-9-]+): ", re.M)


def build():
    for cmd in (["lake", "build"], ["cargo", "build", "--release", "--manifest-path", "rust/Cargo.toml"]):
        print("$", " ".join(cmd), flush=True)
        run = subprocess.run(cmd, cwd=ROOT)
        if run.returncode != 0:
            sys.exit(f"build failed: {' '.join(cmd)}")


def run_binary(binary, args, cwd):
    run = subprocess.run([str(binary), *args], cwd=cwd, capture_output=True, timeout=60)
    return run.returncode, run.stdout, run.stderr


def compare(case, lean_binary, rust_binary):
    group, args, cwd = case
    lean = run_binary(lean_binary, args, cwd)
    rust = run_binary(rust_binary, args, cwd)
    return group, args, cwd, lean, rust


# ---------------------------------------------------------------- inputs


def repo_files():
    found = []
    for folder, dirs, files in os.walk(ROOT):
        dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS)
        found += [Path(folder) / f for f in sorted(files) if f.lower().endswith(".mps")]
    return [p.relative_to(ROOT) for p in found]


def materialize_mutants(work, source):
    """Mutant files of every dataset/<source>/*.jsonl, one folder per list."""
    folders = []
    for catalog in sorted((ROOT / "dataset" / source).glob("*.jsonl")):
        out = work / source / catalog.stem
        out.parent.mkdir(parents=True, exist_ok=True)
        cmd = [sys.executable, "dataset/mutants.py", "materialize", str(catalog.relative_to(ROOT)), str(out)]
        run = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
        if run.returncode != 0:
            sys.exit(f"materialize failed for {catalog}: {run.stderr.strip()}")
        ids = {json.loads(line)["id"] for line in catalog.read_text(encoding="utf-8").splitlines() if line.strip()}
        expected = len(ids)
        written = sorted(out.glob("*.mps"))
        if len(written) != expected:
            sys.exit(f"{catalog}: expected {expected} mutants, materialize wrote {len(written)}")
        print(f"materialized {len(written)} mutants of {catalog.relative_to(ROOT)}", flush=True)
        folders.append((catalog.stem, written))
    return folders


def variant(src, folder, edit):
    folder.mkdir(parents=True, exist_ok=True)
    dst = folder / src.name
    dst.write_bytes(edit(src.read_bytes()))
    return dst


def other_device(data):
    """The same file as the other profiled device saved it."""
    vmp300, vmp3 = b"Device : VMP-300", b"Device : VMP3"
    return data.replace(vmp300, b"\0").replace(vmp3, vmp300).replace(b"\0", vmp3)


def without_version(data):
    lines = data.split(b"\n")
    return b"\n".join(l for l in lines if not l.startswith(b"EC-LAB for windows v"))


def field(s):
    b = s.encode("utf-8") if isinstance(s, str) else s
    return b + b" " * max(0, FIELD - len(b))


def row(label, cells):
    return field(label) + b"".join(field(c) for c in cells)


def synthetic(name, rows, header=b"EC-LAB SETTING FILE", extra=(), count=b"1", eol=b"\r\n"):
    lines = [header, b"", b"Number of linked techniques : " + count, b"", *extra, b"Technique : 1",
             name.encode("utf-8") if isinstance(name, str) else name, *rows]
    return eol.join(lines) + eol


def edge_files():
    """Hand-made inputs for the error paths and the less common branches."""
    v1162 = [b"EC-LAB for windows v11.62 (software)", b""]
    v1150 = [b"EC-LAB for windows v11.50 (software)", b""]
    vmp3 = [b"Device : VMP3", b""]
    ocv_rows = [row("tR (h:m:s)", ["0:00:10"]), row("dER/dt (mV/h)", ["0"]), row("record", ["Ewe"]),
                row("dER (mV)", ["0"]), row("dtR (s)", ["1"]), row("E range min (V)", ["-10"]),
                row("E range max (V)", ["10"])]
    mb_native = [
        row("Ns", ["0", "1", "2", "3"]), row("ctrl_type", ["CC", "CV", "OCV", "CC-CV"]),
        row("Apply I/C", ["I", "I", "I", "I"]), row("current/potential", ["current", "potential", "current", "current"]),
        row("ctrl1_val", ["-0.0785", "3.6125", "1", "-2,50000"]), row("ctrl1_val_unit", ["xA", "V", "mA", "µA"]),
        row("ctrl1_val_vs", ["Ictrl", "Li", "", "Ref"]), row("ctrl2_val", ["1.23456", "", "", "4.2001"]),
        row("ctrl2_val_unit", ["V", "", "", "V"]), row("ctrl3_val", ["", "", "", "1e-3"]),
        row("ctrl3_val_unit", ["", "", "", "mA"]), row("charge/discharge", ["charge", "Charge", "Plating", ""]),
        row("lim_nb", ["3", "2", "1", "1"]),
        row("lim1_type", ["Q", "|I|", "FOO", "|Q|"]), row("lim1_comp", [">=", "=>", "<", "<"]),
        row("lim1_value", ["1.00005", "2", "3", "0.5"]), row("lim1_value_unit", ["mAh", "V", "h", "C"]),
        row("lim1_action", ["End technique", "Stop experiment", "Goto sequence", "stop"]),
        row("lim1_seq", ["", "", "5", ""]),
        row("lim2_type", ["Time", "Ece", "", ""]), row("lim2_comp", ["<=", ">", "", ""]),
        row("lim2_value", ["1", "0.1", "", ""]), row("lim2_value_unit", ["kh", "mA", "", ""]),
        row("lim2_action", ["Next technique", "Stop", "", ""]),
        row("lim3_type", ["Ewe-Ece", "", "", ""]), row("lim3_comp", ["=", "", "", ""]),
        row("lim3_value", ["4", "", "", ""]), row("lim3_value_unit", ["mV", "", "", ""]),
        row("lim3_action", ["Next sequence", "", "", ""]),
        row("rec_nb", ["2", "1", "0", "1"]), row("rec1_type", ["Q", "FOO", "", "Power"]),
        row("rec1_value", ["0.12345", "1", "", "2"]), row("rec1_value_unit", ["mA.h", "s", "", "W"]),
        row("rec2_type", ["|I|", "", "", ""]), row("rec2_value", ["1", "", "", ""]),
        row("rec2_value_unit", ["V", "", "", ""]),
        row("I Range", ["100 µA", "7 mA", "Auto", "100 μA"]), row("Bandwidth", ["5", "5", "5", "5"]),
    ]
    vmp300_eis = [row("Ns", ["0", "1", "2", "3"]), row("Mode", ["Single sine"] * 4),
                  row("fi", ["7.000", "7.0000001", "7000.001", "7000000000000000000000e-15"]),
                  row("unit fi", ["MHz", "MHz", "kHz", "MHz"]),
                  row("ff", ["7e6", "0,0070001", "70", "6999999.99999999999999999"]),
                  row("unit ff", ["Hz", "GHz", "MHz", "Hz"]),
                  row("Va (mV)", ["10"] * 4), row("nc cycles", ["0"] * 4), row("goto Ns'", ["0"] * 4)]
    gcpl_rows = [row("Ns", ["0", "1"]), row("Set I/C", ["I", "I"]), row("Is", ["0", "1"]),
                 row("t1 (h:m:s)", ["0:00:00", "0:00:01"]), row("tM (h:m:s)", ["0:00:00", "0"]),
                 row("dt1 (s)", ["1.0", "0"]), row("EM (V)", ["4.1", "x"]), row("EL (V)", ["pass", "PASS"]),
                 row("dxM", ["0", "0"]), row("delta SoC (%)", ["pass", "pass"]),
                 row("tR (h:m:s)", ["0:00:05", "0:00:00"]), row("nc cycles", ["1", "1_0"]),
                 row("goto Ns'", ["9999", "1"])]
    mb_rows = [row("Ns", ["0", "1", "2", "3"]), row("ctrl_type", ["CC-CV", "PEIS", "Loop", "CR"]),
               row("Apply I/C", ["C x N", "I", "", ""]), row("N", ["0", "", "", ""]),
               row("ctrl1_val", ["1", "5", "", ""]), row("ctrl1_val_unit", ["µA", "mV", "", ""]),
               row("ctrl2_val", ["3.6", "1.0000001", "", ""]), row("ctrl2_val_unit", ["V", "MHz", "", ""]),
               row("ctrl3_val", ["-0", "1e99999999999999999999999999999999999", "", ""]),
               row("ctrl3_val_unit", ["mA", "uHz", "", ""]), row("ctrl_seq", ["", "", "2", ""]),
               row("ctrl_repeat", ["", "", "1_000", ""]), row("lim_nb", ["1", "4", "0", "0"]),
               row("lim1_type", ["Time", "", "", ""]), row("lim1_comp", [">", "", "", ""]),
               row("lim1_Q", ["", "", "", ""]), row("lim1_value", ["0", "", "", ""]),
               row("lim1_value_unit", ["min", "", "", ""]), row("lim1_action", ["GOTO SEQUENCE", "", "", ""]),
               row("lim1_seq", ["99999999999999999999", "", "", ""]), row("rec_nb", ["1", "0", "0", "0"]),
               row("rec1_type", ["I", "", "", ""]), row("rec1_value", ["1,5", "", "", ""]),
               row("rec1_value_unit", ["mA", "", "", ""]), row("I Range", ["100 nA", "10 nA", "1 mA", "1 A"]),
               row("Bandwidth", ["8", "007", "99999999999999999999999", "1_0"])]
    files = {
        "empty.mps": b"",
        "bom-only.mps": b"\xef\xbb\xbf",
        "newline-only.mps": b"\n",
        "header-only.mps": b"EC-LAB SETTING FILE",
        "header-trailing-space.mps": b"EC-LAB SETTING FILE \r\n",
        "header-lowercase.mps": b"ec-lab setting file\r\nNumber of linked techniques : 1\r\nTechnique : 1\r\nX\r\n",
        "missing-header.mps": b"Number of linked techniques : 1\r\n\r\nTechnique : 1\r\nOpen Circuit Voltage\r\n"
                              + row("tR (h:m:s)", ["0:00:01"]) + b"\r\n",
        "invalid-utf8-header.mps": b"EC-LAB SETTING FILE\xff\r\n",
        "invalid-utf8.mps": synthetic(b"Name \xff\xfe", [row("Ns", ["0", "1"]), b"unit\xe2\x82" + b" " * 15
                                      + b"\xb5A" + b" " * 18 + b"mA", row(b"x\xc0\xaf", [b"\xed\xa0\x80"])]),
        "nul-bytes.mps": synthetic("Open\x00Circuit", [row("tR (h:m:s)", ["0:00:\x0001"])]),
        "cr-only.mps": b"EC-LAB SETTING FILE\rNumber of linked techniques : 1\rTechnique : 1\rLoop\r",
        "lf-no-final-newline.mps": synthetic("Loop", [row("goto Ne", ["0"]), row("nt times", ["1"])], eol=b"\n")[:-1],
        "bom-crlf.mps": b"\xef\xbb\xbf" + synthetic("Open Circuit Voltage", [row("tR (h:m:s)", ["0:61:00"])]),
        "no-techniques.mps": b"EC-LAB SETTING FILE\r\n\r\nNumber of linked techniques : 0\r\n",
        "count-twice.mps": synthetic("Wait", [row("select", ["1"]), row("td (h:m:s)", ["0:00:1"]),
                                              row("from", ["2"])], extra=[b"Number of linked techniques : 1"]),
        "count-not-number.mps": synthetic("Wait", [row("select", ["0"])], count=b"one"),
        "technique-numbers.mps": (synthetic("Open Circuit Voltage", [row("tR (h:m:s)", ["0:00:01"])], count=b"4")
                                  + b"Technique : x\r\nLoop\r\n" + row("goto Ne", ["+1"]) + b"\r\n"
                                  + b"Technique :\r\n\r\nTechnique: 99999999999999999999999\r\nLoop\r\n"
                                  + row("goto Ne", ["99999999999999999999999"]) + b"\r\n" + row("nt times", ["x"])),
        "padded-row-after-header.mps": synthetic(row("Ns", ["0"]), [row("ctrl_type", ["Rest"])]),
        "empty-label.mps": synthetic("Synthetic", [row("", ["1"]), b" " * 25 + b"x"]),
        "short-rows.mps": synthetic("Modulo Bat", [b"Ns", b"ctrl_type           Rest", b"lim_nb", b"rec_nb"]),
        "mb-implicit.mps": synthetic("Modulo Bat", [row("ctrl_type", ["Rest"]), row("lim_nb", ["1"]),
                                                    row("rec_nb", ["0"]), row("lim1_type", ["Ewe"]),
                                                    row("lim1_action", ["Goto sequence"]), field("lim1_seq")]),
        "mb-ns-only.mps": synthetic("Modulo Bat", [b"Ns"]),
        "mb-table-1150.mps": synthetic("Modulo Bat", mb_rows, extra=v1150 + vmp3),
        "mb-table-1162.mps": synthetic("Modulo Bat", mb_rows, extra=v1162 + vmp3),
        "mb-table-btlab.mps": synthetic("Modulo Bat", mb_rows, header=b"BT-LAB SETTING FILE", extra=vmp3),
        "gcpl-1162.mps": synthetic("Galvanostatic Cycling with Potential Limitation", gcpl_rows, extra=v1162),
        "gcpl-1172-vmp3.mps": synthetic("Galvanostatic Cycling with Potential Limitation", gcpl_rows,
                                        extra=[b"EC-LAB for windows v11.72.4 (software)", b"Device : VMP3"]),
        "gcpl-no-dxm.mps": synthetic("Galvanostatic Cycling with Potential Limitation", gcpl_rows[:8], extra=v1150),
        "release-odd.mps": synthetic("Galvanostatic Cycling with Potential Limitation", gcpl_rows,
                                     extra=[b"EC-LAB for windows v011.0062.9 (software)"]),
        "release-huge.mps": synthetic("Modulo Bat", mb_rows,
                                      extra=[b"EC-LAB for windows v99999999999999999999.62 (software)"]),
        "release-bad.mps": synthetic("Modulo Bat", mb_rows, extra=[b"EC-LAB for windows v11.62.x (software)",
                                                                   b"EC-LAB for windows v11 (software)"]),
        "release-underscore.mps": synthetic("Modulo Bat", mb_rows, extra=[b"EC-LAB for windows v1_1.6_2 (software)"]),
        "device-variants.mps": synthetic("Modulo Bat", mb_rows, extra=[b"Device: VMP-300", b"Device :VMP3 "]),
        "eis-vmp3.mps": synthetic("Potentio Electrochemical Impedance Spectroscopy",
                                  [row("Ns", ["0", "1", "2"]), row("Mode", ["Single sine", "Single sine", "Multi sine"]),
                                   row("fi", ["1.000", "0,0010000001", "+1E+6"]), row("unit fi", ["MHz", "GHz", "Hz"]),
                                   row("ff", ["-1", "0", "1e-1_0"]), row("unit ff", ["μHz", "nHz", "V"]),
                                   row("Va (mV)", ["abc", "", "x"]), row("nc cycles", ["0", "2", "x"]),
                                   row("goto Ns'", ["0", "2", "0"])], extra=v1162 + vmp3),
        # Unversioned, so that each --assume-ec-lab flag set picks its own VMP-300 ceiling.
        "eis-vmp300.mps": synthetic("Potentio Electrochemical Impedance Spectroscopy", vmp300_eis,
                                    extra=[b"Device : VMP-300", b""]),
        "eis-vmp300-1150.mps": synthetic("Potentio Electrochemical Impedance Spectroscopy", vmp300_eis,
                                         extra=v1150 + [b"Device : VMP-300", b""]),
        "eis-vmp300-1172.mps": synthetic("Potentio Electrochemical Impedance Spectroscopy", vmp300_eis,
                                         extra=[b"EC-LAB for windows v11.72.4 (software)", b"Device : VMP-300"]),
        # Native Modulo Bat tokens EC-Lab replaces, with and without a version line.
        "mb-native-1162.mps": synthetic("Modulo Bat", mb_native, extra=v1162 + [b"Device : VMP-300", b""]),
        "mb-native.mps": synthetic("Modulo Bat", mb_native, extra=[b"Device : VMP3", b""]),
        # Native row labels: a row too many, rows missing at the end, an Ns row, Multi sine, references.
        "rows-extra-1162.mps": synthetic("Open Circuit Voltage", ocv_rows + [row("foo", ["1"])], extra=v1162),
        "rows-short-1150.mps": synthetic("Open Circuit Voltage", ocv_rows[:-2], extra=v1150),
        "rows-loop-1162.mps": synthetic("Loop", [row("Ns", ["0"]), row("nt times", ["1"]), row("goto Ne", ["1"])],
                                        extra=v1162),
        "rows-multisine-1162.mps": synthetic("Potentio Electrochemical Impedance Spectroscopy",
                                             [row("Mode", ["Multi sine"]), row("vs.", ["Li"])], extra=v1162),
        "rows-references.mps": synthetic("Cyclic Voltammetry",
                                         [row("Ns", ["0", "1", "2", "3"]), row("vs.", ["", "Li", "<None>", "Ictrl"]),
                                          row("EM1 vs.", ["Ref", "Eoc", "", "ictrl"]),
                                          row("vs. x", ["", "", "", ""])]),
        "bcd.mps": synthetic("Battery Capacity Determination",
                             [row("Ns", ["0", "1", "2"]), row("Set I/C", ["I", "C / N", "x"]),
                              row("Is1", ["+0", "1", ""]), row("unit Is1", ["V", "", ""]),
                              row("N1", ["", "0", ""]), row("I1 sign", ["", "> 0", ""]),
                              row("t1 (h:m:s)", ["1:00:00", "", "0:0:0.0.0"]), row("EM1 (V)", ["1", "2", "3"]),
                              row("Set I/C", ["C x N", "C x N", "I"]), row("N2", ["2", "2", ""]),
                              row("I2 sign", ["< 0", "> 0", "?"]), row("Is2", ["", "", "-1"]),
                              row("unit Is2", ["", "", "µA"])]),
        "bcd-one-basis.mps": synthetic("Battery Capacity Determination", [row("Set I/C", ["I"])]),
        "cccv.mps": synthetic("CCCV cycling",
                              [row("Ns", ["0", "1", "2"]), row("Apply", ["1", "2", "0"]), row("Hold", ["1", "0", "x"]),
                               row("Rest", ["0", "0", "1"]), row("App_NbL", ["2", "", ""]),
                               row("App_L1_Typ", ["Ece", "", ""]), row("App_L1_Val", ["1e", "", ""]),
                               row("App_L2_Typ", ["dQ", "", ""]), row("App_Nb_R", ["0", "", ""]),
                               row("Hold_Nb_L", ["5", "", ""]), row("Hold_Nb_R", ["1", "", ""]),
                               row("Rest_Nb_L", ["", "", "0"]), row("Rest_Nb_R", ["", "", "0"]),
                               row("Glob_Nb_L", ["0", "1", "0"]), row("go back", ["1", "1", "1"]),
                               row("nc", ["1", "0", "3"]), row("Ns'", ["1", "9", "2"])]),
        "modular.mps": synthetic("Modular Potentio",
                                 [row("Ns", ["0", "1", "2", "3"]), row("Mode", ["2", "1", "0", "+1"]),
                                  row("dE/dt", ["1", "", "", ""]), row("dE/dt unit", ["µV/h", "", "", ""]),
                                  row("Ei (V)", ["0", "", "", ""]), row("Ef (V)", ["x", "", "", ""]),
                                  row("ts (h:m:s)", ["", "1:00:00", "", ""]), row("Es (V)", ["", "1", "", ""]),
                                  row("Imin", ["", "Pass", "", ""]), row("Imax", ["", "2", "", ""]),
                                  row("unit Imax", ["", "mV", "", ""]), row("tR (h:m:s)", ["", "", "0:00:00", ""]),
                                  row("nc cycles", ["0", "1", "2", "0"]), row("goto Ns'", ["0", "0", "2", ""]),
                                  row("I Range", ["1 mA", "1 mA", "1 mA", "1 mA"]),
                                  row("Bandwidth", ["5", "5", "5", "5 "])]),
        "modular-galvano.mps": synthetic("Modular Galvano",
                                         [row("Mode", ["2"]), row("dI/dt", ["1"]), row("dunit dI/dt", ["mA/mn/s"]),
                                          row("Ii", ["1"]), row("unit Ii", ["μA"]), row("If", ["2"]),
                                          row("unit If", ["uA"]), row("EL (V)", ["p"]), row("nc cycles", ["1"]),
                                          row("goto Ns'", ["0"])], header=b"BT-LAB SETTING FILE"),
        "modular-headerless.mps": synthetic("Modular Galvano", [row("Mode", ["0", "1"])]),
        "wait-and-loop.mps": (synthetic("Open Circuit Voltage", [row("tR (h:m:s)", ["0:00:01"])], count=b"3",
                                        extra=v1162)
                              + b"Technique : 2\r\nWait\r\n" + row("select", ["1"]) + b"\r\n"
                              + row("td (h:m:s)", ["1_0:00:00"]) + b"\r\n" + row("from", ["1"]) + b"\r\n"
                              + row("tech. num.", ["2"]) + b"\r\nTechnique : 3\r\nLoop\r\n"
                              + row("goto Ne", ["+2"]) + b"\r\n" + row("nt times", ["-1"]) + b"\r\n"),
        "sweeps.mps": (synthetic("Cyclic Voltammetry", [row("dE/dt", ["-1"]), row("dE/dt unit", [""])], count=b"5")
                       + b"Technique : 2\r\nTafel Plot\r\n" + row("dE/dt", ["1.2.3"]) + b"\r\n"
                       + b"Technique : 3\r\nExternal Application\r\n" + field("App Name") + b"   \r\n"
                       + b"Technique : 4\r\nChronoamperometry / Chronocoulometry\r\n" + row("Ns", ["0"]) + b"\r\n"
                       + row("ti (h:m:s)", ["0:00:00,5"]) + b"\r\n" + row("nc cycles", ["1"]) + b"\r\n"
                       + b"Technique : 5\r\nChronopotentiometry\r\n" + row("ts (h:m:s)", ["::"]) + b"\r\n"
                       + row("goto Ns'", ["0"]) + b"\r\n"),
        "unknown-technique.mps": synthetic("Galvanostatic Cycling with Potential Limitation 2",
                                           [row("Ns", ["0", "1"]), row("EM (V)", ["abc"]), row("Ns", ["0", "1"])]),
        "long-scalar.mps": synthetic("External Application", [field("App Name") + b"x" * 300,
                                                              field("Parameters") + "µ".encode() * 40]),
    }
    return files


# ---------------------------------------------------------------- fuzzing

TOKENS = ["", "0", "1", "2", "3", "4", "5", "7", "8", "9", "10", "12", "13", "+12", "-1", "+", "-", "x", "abc",
          "pass", "PASS", "p", "0.000", "1.5", "1,5", "1e3", "1E-3", "2e+", "1e1_0", "1_0", "_1", "1__0",
          "007", "9999", "99999999999999999999999", "-0", "+0.0", ".", ",", "1..2", "0:00:00", "1:60:00",
          "0:00:60", "0:01:43,25", "0:0:0.0.0", "1_0:00:00", "MHz", "kHz", "Hz", "GHz", "mHz", "uHz",
          "µHz", "μHz", "nHz", "V", "mV", "A", "mA", "µA", "μA", "uA", "nA", "100 nA",
          "10 nA", "1 mA", "s", "mn", "h", "d", "ms", "min", "mV/s", "mA/mn", "I", "C / N", "C x N", "> 0",
          "< 0", "Time", "Ewe", "Ece", "Q", "Goto sequence", "Next sequence", "CC", "CV", "CC-CV", "PEIS",
          "Rest", "Loop", "CR", "Single sine", "Ns", "lim_nb", "dxM", "µ", "\xff", "\xed\xa0\x80"]


def encode_token(token):
    # Strings with code points U+0080..U+00FF that are not µ stand for raw single bytes.
    if token in ("\xff", "\xed\xa0\x80"):
        return token.encode("latin-1")
    return token.encode("utf-8")


def fuzz_one(rng, seed):
    lines = seed.split(b"\n")
    for _ in range(rng.randint(1, 3)):
        if not lines:
            break
        op = rng.random()
        i = rng.randrange(len(lines))
        line = lines[i]
        crlf = line.endswith(b"\r")
        body = line[:-1] if crlf else line
        if op < 0.55 and len(body) > FIELD:
            # Replace one cell, keeping the field width most of the time.
            cells = (len(body) - 1) // FIELD
            j = FIELD * (1 + rng.randrange(cells))
            new = encode_token(rng.choice(TOKENS))
            width = FIELD if rng.random() < 0.85 else rng.choice([0, 5, 19, 21, 40])
            new = new[:width] + b" " * max(0, width - len(new)) if width else new
            body = body[:j] + new + body[j + FIELD:]
        elif op < 0.65:
            body = encode_token(rng.choice(TOKENS))[:FIELD].ljust(FIELD) + body[FIELD:]
        elif op < 0.72:
            del lines[i]
            continue
        elif op < 0.79:
            lines.insert(i, line)
            continue
        elif op < 0.84 and i + 1 < len(lines):
            lines[i], lines[i + 1] = lines[i + 1], lines[i]
            continue
        elif op < 0.88:
            body = body.replace(b"VMP-300", b"VMP3").replace(b"v11.62", rng.choice([b"v11.50", b"v11.72", b"v11.40"]))
        elif op < 0.92:
            body = body[:rng.randrange(len(body) + 1)]
        elif op < 0.96:
            k = rng.randrange(len(body) + 1)
            body = body[:k] + bytes(rng.randrange(256) for _ in range(rng.randint(1, 3))) + body[k:]
        else:
            crlf = not crlf
        lines[i] = body + (b"\r" if crlf else b"")
    data = b"\n".join(lines)
    if rng.random() < 0.03:
        data = data[:rng.randrange(len(data) + 1)]
    return data


# ---------------------------------------------------------------- cases


def extra_files(patterns):
    """Files outside the repository, from paths or glob patterns; each pattern must match a file."""
    found = []
    for pattern in patterns:
        matches = sorted(Path(m).resolve() for m in glob.glob(os.path.expanduser(pattern)) if Path(m).is_file())
        if not matches:
            sys.exit(f"--extra {pattern}: no such file")
        found += [m for m in matches if m not in found]
    return found


def collect_cases(work, fuzz, seed, extra=()):
    cases = []
    counts = {}

    def add(group, args, cwd=ROOT):
        cases.append((group, [str(a) if not isinstance(a, bytes) else a for a in args], cwd))
        counts[group] = counts.get(group, 0) + 1

    seeds = repo_files()
    for path in seeds:
        for flags in FLAG_SETS:
            add("repo", [*flags, path])
    add("repo", ["--summary", *seeds])

    variants = {
        "device": other_device,
        "unversioned": without_version,
        "btlab": lambda d: d.replace(b"EC-LAB SETTING FILE", b"BT-LAB SETTING FILE", 1),
    }

    def add_variants(group, path, folder):
        for name, edit in variants.items():
            copy = variant(path, folder / name, edit)
            if name == "unversioned":
                add(group, [copy])
                add(group, ["--assume-ec-lab=11.50", copy])
                add(group, ["--assume-ec-lab=11.72", copy])
            else:
                add(group, [copy])

    for group, source in (("mutants", "catalog"), ("labels", "labels")):
        for stem, mutants in materialize_mutants(work, source):
            for path in mutants:
                add(group, ["--", path])
                add(group, ["--summary", "--strict", path])
                add_variants(group, path, work / "variants" / source / stem)
            # Many files per call, as dataset/mutants.py lints them.
            for start in range(0, len(mutants), 300):
                add(group, ["--", *mutants[start:start + 300]])

    for k, path in enumerate(extra_files(extra)):
        for flags in FLAG_SETS:
            add("extra", [*flags, path])
        add_variants("extra", path, work / "variants" / "extra" / f"{k:03d}")

    edge = work / "edge"
    edge.mkdir()
    for name, data in edge_files().items():
        (edge / name).write_bytes(data)
        for flags in FLAG_SETS:
            add("edge", [*flags, edge / name])
    add("edge", ["--summary", *sorted(edge.iterdir())])

    sample = seeds[0]
    unreadable = work / "unreadable"
    unreadable.mkdir()
    noperm = unreadable / "no-permission.mps"
    shutil.copy(ROOT / sample, noperm)
    noperm.chmod(0)
    loop = unreadable / "loop.mps"
    os.symlink("loop.mps", loop)
    os.symlink("nowhere.mps", unreadable / "dangling.mps")
    for args in [
        [], ["--help"], ["-h"], ["--summary", "-h", "missing.mps"], ["--bogus"], ["-"], ["--summary"],
        ["--strict", "--"], ["--assume-ec-lab"], ["--assume-ec-lab=11.40", sample],
        ["--assume-ec-lab=11.62", "--assume-ec-lab=11.50", sample], [sample, "--bogus"],
        ["--", "--summary"], ["--", "-h"], ["--summary", "--", "-x.mps", sample], ["--", "--", sample],
        ["missing.mps"], [sample, "missing.mps", sample], ["missing.mps", "also-missing.mps"],
        [""], [work], [noperm], [loop], [unreadable / "dangling.mps"], [Path(sample) / "child.mps"],
        ["a" * 300 + ".mps"], [b"not-utf8-\xff\xfe-\xe2\x82.mps"], ["/dev/null"], ["--summary", "--strict", sample, sample],
        ["--SUMMARY", sample], ["--summary=1", sample], ["--strict", work, sample],
    ]:
        add("cli", args)

    if fuzz:
        rng = random.Random(seed)
        blobs = [(ROOT / p).read_bytes() for p in seeds]
        folder = work / "fuzz"
        folder.mkdir()
        for k in range(fuzz):
            path = folder / f"{k:05d}.mps"
            path.write_bytes(fuzz_one(rng, rng.choice(blobs)))
            add("fuzz", [*rng.choice(FLAG_SETS), path])
    return cases, counts


def lean_codes():
    """Diagnostic codes the Lean rules can emit, read from their string literals.
    Matched values such as `some "CC-CV"`, device names and lists of names such as
    `["CC", "CV", "CC-CV"]` are not codes."""
    literal = re.compile(r'(?<!some )(?<!name := )"([A-Z]+(?:-[A-Z0-9]+)+)"')
    string_list = re.compile(r'\[\s*"[^\]]*\]')
    # A code without a hyphen, such as DECIMALS, is found where it follows the line it is reported at.
    after_line = re.compile(r'\bline "([A-Z][A-Z0-9]*(?:-[A-Z0-9]+)*)"')
    found = set()
    for path in (ROOT / "MpsLint").rglob("*.lean"):
        text = string_list.sub("", path.read_text(encoding="utf-8"))
        found |= set(literal.findall(text)) | set(after_line.findall(text))
    return found


def show(value):
    return value.decode("utf-8", "backslashreplace") if isinstance(value, bytes) else str(value)


def report(mismatch):
    group, args, cwd, lean, rust = mismatch
    print(f"\nMISMATCH [{group}] cwd={cwd} args={' '.join(show(a) for a in args)[:400]}")
    if lean[0] != rust[0]:
        print(f"  exit: lean {lean[0]}, rust {rust[0]}")
    for name, a, b in (("stdout", lean[1], rust[1]), ("stderr", lean[2], rust[2])):
        if a != b:
            diff = difflib.unified_diff(show(a).splitlines(), show(b).splitlines(), "lean", "rust", lineterm="", n=1)
            print(f"  {name}:")
            for line in list(diff)[:20]:
                print("    " + line)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--no-build", action="store_true", help="use the existing builds")
    parser.add_argument("--fuzz", type=int, default=3000, help="number of random files (default 3000)")
    parser.add_argument("--seed", type=int, default=20261208, help="random seed for the fuzz files")
    parser.add_argument("--jobs", type=int, default=os.cpu_count() or 4)
    parser.add_argument("--keep", type=Path, help="write the inputs to this new folder and keep them")
    parser.add_argument("--lean", type=Path, default=LEAN, help=f"Lean binary (default {LEAN.relative_to(ROOT)})")
    parser.add_argument("--rust", type=Path, default=RUST, help=f"Rust binary (default {RUST.relative_to(ROOT)})")
    parser.add_argument("--extra", nargs="+", default=[], metavar="GLOB",
                        help="also compare these .mps files or glob patterns, read where they are")
    args = parser.parse_args()

    if not args.no_build:
        build()
    lean_binary, rust_binary = args.lean.resolve(), args.rust.resolve()
    for binary in (lean_binary, rust_binary):
        if not binary.exists():
            sys.exit(f"missing {binary}; build it or drop --no-build")

    if args.keep:
        args.keep.mkdir(parents=True, exist_ok=False)
        work = args.keep.resolve()
    else:
        work = Path(tempfile.mkdtemp(prefix="mps-lint-parity-"))
    try:
        cases, counts = collect_cases(work, args.fuzz, args.seed, args.extra)
        mismatches = []
        exits = collections.Counter()
        codes = collections.Counter()
        run = functools.partial(compare, lean_binary=lean_binary, rust_binary=rust_binary)
        with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
            for result in pool.map(run, cases):
                _, _, _, lean, rust = result
                exits[lean[0]] += 1
                codes.update(DIAGNOSTIC.findall(lean[2]))
                if lean != rust:
                    mismatches.append(result)
    finally:
        noperm = work / "unreadable" / "no-permission.mps"
        if noperm.exists():
            noperm.chmod(0o644)
        if not args.keep:
            shutil.rmtree(work, ignore_errors=True)

    for mismatch in mismatches[:25]:
        report(mismatch)
    by_group = {}
    for group, *_ in mismatches:
        by_group[group] = by_group.get(group, 0) + 1
    print()
    for group, n in counts.items():
        print(f"{group:8} {n:6} cases, {by_group.get(group, 0)} mismatches")
    print("exit codes (Lean run): " + ", ".join(f"{code}: {n}" for code, n in sorted(exits.items())))
    print(f"diagnostic codes in the Lean output: {len(codes)} distinct, {sum(codes.values())} lines")
    unseen = sorted(lean_codes() - {c.decode() for c in codes})
    if unseen:
        print("codes in MpsLint/ that no input produced: " + ", ".join(unseen))
    else:
        print("every diagnostic code in MpsLint/ was produced at least once")
    total = sum(counts.values())
    print(f"compared {total} cases (stdout, stderr and exit code): {len(mismatches)} mismatches")
    sys.exit(1 if mismatches else 0)


if __name__ == "__main__":
    main()
