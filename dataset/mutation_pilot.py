"""Compare single-cell MPS mutants with EC-Lab 11.62.9 virtual VMP-300 observations."""
import argparse
import re
import subprocess
import tempfile
from decimal import Decimal
from itertools import zip_longest
from pathlib import Path
from typing import NamedTuple, Optional

SEED = Path(__file__).parent / "vmp300" / "linked.mps"


class Case(NamedTuple):
    stem: str
    technique: int
    row: str
    column: int  # zero-based Ns, or 0 for a scalar
    old: str
    new: str
    native: str  # result of Accept and re-export for the changed cell
    code: str = ""
    saved: Optional[str] = None  # spelling from the native file, when changed


CASES = (
    Case("01-ocv-duration", 1, "tR (h:m:s)", 0, "0:05:00.000", "0:06:30.000", "preserved"),
    Case("02-loop-plus", 13, "goto Ne", 0, "12", "+12", "preserved", saved="12"),
    Case("03-gcpl-rest", 9, "dt1 (s)", 0, "0.000", "1.000", "corrected", "GCPL-REST-INTERVAL", "0.0000"),
    Case("04-bcd-polarity", 8, "Is2", 0, "-0.200", "0.200", "rejected", "BCD-DIRECTION"),
    Case("05-mb-time", 12, "lim1_value", 0, "1.000", "0.000", "rejected", "MPS-QUANTITY"),
    Case("06-mb-time-unit", 12, "lim1_value_unit", 0, "h", "mA", "corrected", "MB-TIME-UNIT", "s"),
    Case("07-mb-peis-unit", 12, "ctrl2_val_unit", 1, "kHz", "mA", "corrected", "MB-PEIS-FREQ-UNIT", "Hz"),
    Case("08-peis-amplitude", 6, "Va (mV)", 0, "10.000", "abc", "corrected", "PEIS-AMPLITUDE", "0.0"),
    Case("09-mb-unused-time-unit", 12, "lim1_value_unit", 1, "h", "mA", "inactive", saved="s"),
)


def generate(folder):
    seed = SEED.read_bytes().split(b"\r\n")
    folder.mkdir(parents=True, exist_ok=False)
    locations = {}
    for case in CASES:
        lines = seed.copy()
        start = lines.index(f"Technique : {case.technique}".encode()) + 2
        end = next((i for i in range(start, len(lines)) if not lines[i]), len(lines))
        (index,) = (i for i in range(start, end) if lines[i][:20].rstrip() == case.row.encode())
        offset = (case.column + 1) * 20
        before = lines[index]
        if before[offset:offset + 20].rstrip() != case.old.encode() or len(case.new.encode()) > 20:
            raise ValueError(f"seed no longer matches {case.stem}")
        lines[index] = before[:offset] + case.new.encode().ljust(20) + before[offset + 20:]
        (folder / f"{case.stem}.mps").write_bytes(b"\r\n".join(lines))
        locations[case.stem] = index + 1
    return locations


def normalize(value):
    if re.fullmatch(r"[0-9]+:[0-5]?[0-9]:[0-5]?[0-9](?:\.[0-9]+)?", value):
        h, m, s = map(Decimal, value.split(":"))
        return ("time", 3600 * h + 60 * m + s)
    if re.fullmatch(r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[Ee][+-]?[0-9]+)?", value):
        return ("number", Decimal(value))
    return ("text", value)


def parameters(path):
    # Keep technique and row order, repeated labels, blank cells and sequence widths.
    lines = path.read_bytes().decode("cp1252").splitlines()
    result = []
    active = False
    for i, line in enumerate(lines):
        if re.fullmatch(r"Technique : [0-9]+", line):
            result.append((line, lines[i + 1], ()))
            active = True
        elif active and line.strip() and not lines[i - 1].startswith("Technique : "):
            cells = tuple(normalize(line[j:j + 20].strip()) for j in range(20, len(line), 20))
            result.append(("row", line[:20].rstrip(), cells))
    if not result:
        raise ValueError(f"no techniques in {path}")
    return result


def read_diagnostics(path, stderr, criterion):
    diagnostics = []
    pattern = re.compile(re.escape(str(path)) + r":(\d+): (warning: )?([A-Z0-9-]+): (.*)")
    for line in stderr.splitlines():
        match = pattern.fullmatch(line)
        if not match:
            raise ValueError(f"unexpected linter output: {line}")
        n, warning, code, message = match.groups()
        if warning and criterion == "accept":
            continue
        # The source line identifies the technique and row. Messages use either
        # zero-based Ns or one-based columns to identify the cell.
        field = re.search(r"\b(Ns|column) (\d+)\b", message)
        ns = None
        if field:
            ns = int(field[2]) - (1 if field[1] == "column" else 0)
        diagnostics.append(("warning" if warning else "error", code, int(n), ns))
    return diagnostics


def score(executable, criterion):
    mismatches = 0
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp) / "mutants"
        locations = generate(folder)
        for case in CASES:
            path = folder / f"{case.stem}.mps"
            run = subprocess.run([executable, "--", path], capture_output=True, text=True)
            if run.returncode not in (0, 1):
                raise ValueError(f"linter failed ({run.returncode}): {run.stderr.strip()}")
            diagnostics = read_diagnostics(path, run.stderr, criterion)
            expected = []
            rejected = case.native == "rejected"
            if rejected or (criterion == "preserve" and case.native == "corrected"):
                severity = "error" if rejected else "warning"
                expected.append((severity, case.code, locations[case.stem], case.column))
            verdict = "match"
            if run.returncode != int(rejected) or diagnostics != expected:
                if not expected and diagnostics:
                    verdict = "false positive"
                elif expected and not diagnostics:
                    verdict = "false negative"
                else:
                    verdict = "diagnostic or exit status mismatch"
                mismatches += 1
            saved = f" (saved {case.saved})" if case.saved is not None else ""
            print(f"{case.stem}: EC-Lab={case.native}{saved}, lint={run.returncode}, {verdict}")
            if verdict != "match":
                print(f"  expected {expected}, received {diagnostics}")
    return int(mismatches > 0)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    modes.add_parser("generate").add_argument("folder", type=Path)
    compare = modes.add_parser("compare")
    compare.add_argument("input", type=Path)
    compare.add_argument("saved", type=Path)
    replay = modes.add_parser("score", help="compare the linter with recorded native outcomes")
    replay.add_argument("executable", type=Path)
    replay.add_argument("--criterion", choices=("accept", "preserve"), default="preserve")
    args = parser.parse_args()
    if args.mode == "generate":
        generate(args.folder)
        return 0
    if args.mode == "score":
        try:
            return score(args.executable.resolve(), args.criterion)
        except (OSError, ValueError) as e:
            parser.exit(2, f"{e}\n")
    original, saved = parameters(args.input), parameters(args.saved)
    if original == saved:
        print("Parameter values and row order match.")
        return 0
    for i, (a, b) in enumerate(zip_longest(original, saved)):
        if a != b:
            print(f"Entry {i + 1}: {a} -> {b}")
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
