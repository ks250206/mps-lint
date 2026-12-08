"""Compare single-cell MPS mutants with EC-Lab 11.62.9 virtual VMP-300 observations."""
import argparse
import re
import subprocess
import tempfile
from decimal import Decimal
from itertools import zip_longest
from pathlib import Path

SEED = Path(__file__).parent / "vmp300" / "linked.mps"
# (filename, technique number, row label, zero-based column, seed value, new value)
CASES = (
    ("01-ocv-duration", 1, "tR (h:m:s)", 0, "0:05:00.000", "0:06:30.000"),
    ("02-loop-plus", 13, "goto Ne", 0, "12", "+12"),
    ("03-gcpl-rest", 9, "dt1 (s)", 0, "0.000", "1.000"),
    ("04-bcd-polarity", 8, "Is2", 0, "-0.200", "0.200"),
    ("05-mb-time", 12, "lim1_value", 0, "1.000", "0.000"),
)
# Observed after pressing Accept in EC-Lab, then re-exporting accepted settings.
NATIVE = {
    "01-ocv-duration": "preserved",
    "02-loop-plus": "preserved",
    "03-gcpl-rest": "corrected",
    "04-bcd-polarity": "rejected",
    "05-mb-time": "rejected",
}


def generate(folder):
    seed = SEED.read_bytes().split(b"\r\n")
    folder.mkdir(parents=True, exist_ok=False)
    for stem, number, label, col, old, new in CASES:
        lines = seed.copy()
        start = lines.index(f"Technique : {number}".encode()) + 2
        end = next((i for i in range(start, len(lines)) if not lines[i]), len(lines))
        (index,) = (i for i in range(start, end) if lines[i][:20].rstrip() == label.encode())
        offset = (col + 1) * 20
        before = lines[index]
        if before[offset:offset + 20].rstrip() != old.encode() or len(new.encode()) > 20:
            raise ValueError(f"seed no longer matches {stem}")
        lines[index] = before[:offset] + new.encode().ljust(20) + before[offset + 20:]
        (folder / f"{stem}.mps").write_bytes(b"\r\n".join(lines))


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


def score(executable, criterion):
    mismatches = 0
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp) / "mutants"
        generate(folder)
        for stem, *_ in CASES:
            native = NATIVE[stem]
            expected_error = native == "rejected" or (criterion == "preserve" and native == "corrected")
            run = subprocess.run([executable, "--", folder / f"{stem}.mps"], capture_output=True, text=True)
            if run.returncode not in (0, 1):
                raise ValueError(f"linter failed ({run.returncode}): {run.stderr.strip()}")
            lint_error = run.returncode == 1
            verdict = "match"
            if expected_error != lint_error:
                verdict = "false positive" if lint_error else "false negative"
                mismatches += 1
            print(f"{stem}: EC-Lab={native}, lint={run.returncode}, {verdict}")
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
