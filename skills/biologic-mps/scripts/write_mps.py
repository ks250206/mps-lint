#!/usr/bin/env python3
"""Serialize ordered EC-Lab / BT-Lab parameter rows and lint the resulting bytes."""
import argparse
import json
import os
import subprocess
import tempfile
from pathlib import Path


def line_bytes(value):
    if not isinstance(value, str) or any(ord(c) < 32 for c in value):
        raise ValueError("labels, names and values must be strings without control characters")
    return value.encode("cp1252")


def field(value):
    data = line_bytes(value)
    if len(data) > 20:
        raise ValueError(f"fixed-width field exceeds 20 bytes: {value!r}")
    return data.ljust(20)


def render(spec):
    headers = {"EC-Lab": b"EC-LAB SETTING FILE", "BT-Lab": b"BT-LAB SETTING FILE"}
    techniques = spec["techniques"]
    if not isinstance(techniques, list) or not techniques:
        raise ValueError("expected an ordered list of techniques")
    lines = [headers[spec["format"]], b"", f"Number of linked techniques : {len(techniques)}".encode(), b""]
    lines.extend(line_bytes(line) for line in spec.get("metadata", []))
    for number, technique in enumerate(techniques, 1):
        name, rows = technique["name"], technique["rows"]
        if not isinstance(rows, list) or not rows:
            raise ValueError(f"missing parameter rows in technique {number}")
        lines.extend([b"", f"Technique : {number}".encode(), line_bytes(name)])
        table = name in ("Modulo Bat", "Modular Galvano", "Modular Potentio") or any(row[0] == "Ns" for row in rows)
        for row in rows:
            if not isinstance(row, list) or len(row) < 2 or (not table and len(row) != 2):
                raise ValueError(f"invalid parameter row in technique {number}")
            key, *cells = row
            payload = b"".join(field(c) for c in cells) if table else line_bytes(cells[0]).ljust(20)
            lines.append(field(key) + payload)
    return b"\r\n".join(lines) + b"\r\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("spec", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--linter", default="mps-lint", help="executable name or absolute path")
    parser.add_argument("--allow-warnings", action="store_true",
                        help="save the file when the linter reports only warnings; by default a warning that "
                             "EC-Lab would change a value, or a part the linter does not check, stops the writer")
    args = parser.parse_args()
    try:
        data = render(json.loads(args.spec.read_text(encoding="utf-8")))
        with tempfile.TemporaryDirectory(dir=args.output.parent) as directory:
            candidate = Path(directory) / args.output.name
            candidate.write_bytes(data)
            strict = [] if args.allow_warnings else ["--strict"]
            subprocess.run([args.linter, "--summary", *strict, "--", str(candidate)], check=True)
            # Publish the exact verified bytes without overwriting an existing protocol.
            os.link(candidate, args.output)
    except (OSError, ValueError, KeyError, IndexError, TypeError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"write_mps: {error}\n")


if __name__ == "__main__":
    main()
