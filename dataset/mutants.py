#!/usr/bin/env python3
"""Single-cell mutants of a native-checked seed: catalog, sampling, EC-Lab labels and scoring.

The catalog lists every mutant of a seed and freezes the linter verdict that defines
the sampling strata. Labels record what EC-Lab did with each mutant. The scorer lints
every labeled mutant again with the current linter, tabulates it against the native
outcome, and estimates the confusion matrix of the whole catalog from a stratified
sample of held-out labels.
"""
import argparse
import hashlib
import json
import math
import random
import re
import subprocess
import tempfile
from collections import Counter, defaultdict
from decimal import Decimal
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
FIELD = 20
HOLDOUT_PERCENT = 30
VERDICTS = ("error", "warning", "pass")
# Marks a mutant drawn by `sample`: a simple random draw within its stratum.
SAMPLING = "stratified-random"
NATIVE = ("rejected", "corrected", "preserved", "inactive")
SEQUENCE_TABLES = ("Modulo Bat", "Modular Galvano", "Modular Potentio")
# Positives of each criterion: (native outcomes, linter verdicts).
CRITERIA = {
    "accept": ({"rejected"}, {"error"}),
    "preserve": ({"rejected", "corrected"}, {"error", "warning"}),
}

NUMBER = re.compile(r"[+-]?(?:[0-9]+(?:[.,][0-9]*)?|[.,][0-9]+)(?:[Ee][+-]?[0-9]+)?")
DURATION = re.compile(r"[0-9]+:[0-9]+:[0-9]+(?:[.,][0-9]+)?")
UNITS = (("A", "mA", "µA", "nA"), ("V", "mV"), ("MHz", "kHz", "Hz", "mHz"), ("d", "h", "mn", "s", "ms"))
DIAGNOSTIC = re.compile(r"(.*?):([0-9]+): (warning: )?([A-Z0-9-]+): ")


class Cell(NamedTuple):
    technique: int  # technique number in the file, from 1
    name: str
    row: int  # parameter row within the technique, from 0
    key: str
    column: int  # Ns, or 0 for a scalar row
    value: str
    line: int  # line index in the file, from 0
    table: bool


def text(data):
    return data.decode("cp1252").strip()


def read_seed(path):
    return read_seed_bytes(Path(path).read_bytes(), path)


def read_seed_bytes(data, source="settings"):
    """Split a settings file into lines and cells as the linter does (20-byte fields)."""
    lines = data.split(b"\r\n")
    cells = []
    i = 0
    while i < len(lines):
        found = re.fullmatch(rb"Technique : ([0-9]+)", lines[i])
        if not found:
            i += 1
            continue
        number, name, start = int(found[1]), text(lines[i + 1]), i + 2
        end = start
        while end < len(lines) and lines[end].strip() and not lines[end].startswith(b"Technique : "):
            end += 1
        table = name in SEQUENCE_TABLES or any(lines[j][:FIELD].strip() == b"Ns" for j in range(start, end))
        for row, j in enumerate(range(start, end)):
            raw, key = lines[j], text(lines[j][:FIELD])
            if table:
                for column, offset in enumerate(range(FIELD, len(raw), FIELD)):
                    cells.append(Cell(number, name, row, key, column, text(raw[offset:offset + FIELD]), j, True))
            else:
                cells.append(Cell(number, name, row, key, 0, text(raw[FIELD:]), j, False))
        i = end
    if not cells:
        raise ValueError(f"no technique rows in {source}")
    return lines, cells


def mutate(lines, cell, new):
    data = new.encode("cp1252")
    if len(data) > FIELD:
        raise ValueError(f"value exceeds {FIELD} bytes: {new!r}")
    raw = lines[cell.line]
    if cell.table:
        offset = FIELD * (cell.column + 1)
        raw = raw[:offset] + data.ljust(FIELD) + raw[offset + FIELD:]
    else:
        raw = raw[:FIELD] + data.ljust(FIELD)
    changed = list(lines)
    changed[cell.line] = raw
    return b"\r\n".join(changed)


def relative(path):
    return Path(path).resolve().relative_to(ROOT).as_posix()


def mutant_id(seed, technique, row, column, new):
    key = f"{seed}|{technique}|{row}|{column}|{new}"
    return hashlib.sha1(key.encode()).hexdigest()[:12]


def split_of(record):
    """Held-out labels are only scored. A label may pin itself to dev (e.g. hand-picked cases)."""
    if record.get("split"):
        return record["split"]
    return "holdout" if int(record["id"][:8], 16) % 100 < HOLDOUT_PERCENT else "dev"


def operators(value, siblings):
    """Mutation operators by the kind of value the seed stores in the cell."""
    result = [("empty", ""), ("text", "abc")]
    if DURATION.fullmatch(value):
        result += [("zero", "0:00:00.000"), ("minutes-60", "0:60:00.000"), ("long", "999:00:00.000")]
    elif NUMBER.fullmatch(value):
        if normalize(value) != ("number", 0):
            result.append(("zero", "0"))
        result.append(("negate", value[1:] if value.startswith("-") else "-" + value.lstrip("+")))
        result.append(("large", "99999"))
        if not value.startswith(("+", "-")):
            result.append(("plus-sign", "+" + value))
        if "." in value:
            result.append(("comma", value.replace(".", ",")))
    elif any(value in group for group in UNITS):
        group = next(g for g in UNITS if value in g)
        result.append(("unit-same", group[(group.index(value) + 1) % len(group)]))
        result.append(("unit-foreign", "Hz" if group[0] == "A" else "mA"))
    else:
        result += [("sibling", s) for s in siblings[:2]]
    seen, unique = {value}, []
    for op, new in result:
        if new not in seen:
            seen.add(new)
            unique.append((op, new))
    return unique


def normalize(value):
    if DURATION.fullmatch(value):
        h, m, s = (Decimal(part.replace(",", ".")) for part in value.split(":"))
        return ("time", 3600 * h + 60 * m + s)
    if NUMBER.fullmatch(value):
        return ("number", Decimal(value.replace(",", ".")))
    # EC-Lab writes the micro prefix as "u" (it saves "µA" as "uA").
    return ("text", value.replace("\u00b5", "u").replace("\u03bc", "u"))


def lint_files(linter, paths):
    """Return {path: [(severity, code, line)]} for files linted together in chunks."""
    found = {Path(p): [] for p in paths}
    for start in range(0, len(paths), 300):
        chunk = [str(p) for p in paths[start:start + 300]]
        run = subprocess.run([str(linter), "--", *chunk], capture_output=True, text=True)
        if run.returncode not in (0, 1):
            raise ValueError(f"linter failed ({run.returncode}): {run.stderr.strip()}")
        for line in run.stderr.splitlines():
            match = DIAGNOSTIC.match(line)
            if not match:
                raise ValueError(f"unexpected linter output: {line}")
            path, number, warning, code = match.groups()
            found[Path(path)].append(("warning" if warning else "error", code, int(number)))
    return found


def verdict(diagnostics):
    """COVERAGE-* warnings say a part was not examined; they are not predictions."""
    if any(s == "error" for s, _, _ in diagnostics):
        return "error"
    if any(s == "warning" and not c.startswith("COVERAGE-") for s, c, _ in diagnostics):
        return "warning"
    return "pass"


def lint_mutants(linter, records):
    """Lint each record's mutant; returns {id: (verdict, codes, diagnostic at the mutated row)}."""
    seeds = {}
    result = {}
    with tempfile.TemporaryDirectory() as tmp:
        paths = {}
        for record in records:
            seed = record["seed"]
            if seed not in seeds:
                seeds[seed] = read_seed(ROOT / seed)
            lines, cells = seeds[seed]
            cell = find_cell(cells, record)
            path = Path(tmp) / f"{record['id']}.mps"
            path.write_bytes(mutate(lines, cell, record["new"]))
            paths[path] = (record["id"], cell.line + 1)
        for path, diagnostics in lint_files(linter, list(paths)).items():
            mutant, line = paths[path]
            codes = sorted({c for _, c, _ in diagnostics})
            result[mutant] = (verdict(diagnostics), codes, any(n == line for _, _, n in diagnostics))
    return result


def find_cell(cells, record):
    for cell in cells:
        if (cell.technique, cell.row, cell.column) == (record["technique"], record["row"], record["column"]):
            if cell.key != record["key"]:
                raise ValueError(f"{record['id']}: seed row {cell.row} is {cell.key!r}, not {record['key']!r}")
            return cell
    raise ValueError(f"{record['id']}: no cell at technique {record['technique']} row {record['row']}")


def read_jsonl(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


def write_jsonl(path, records, mode="x"):
    with open(path, mode, encoding="utf-8") as f:
        for record in records:
            f.write(json.dumps(record, ensure_ascii=False) + "\n")


def seed_digest(seed):
    return hashlib.sha256((ROOT / seed).read_bytes()).hexdigest()


def check_seed(record):
    """The seed on disk must be the file the mutant was cut from, as the catalog recorded it."""
    if "seed_sha256" not in record:
        raise ValueError(f"{record['id']}: no seed_sha256; draw it again from the catalog")
    if record["seed_sha256"] != seed_digest(record["seed"]):
        raise ValueError(f"{record['id']}: {record['seed']} changed since the mutant was cataloged")


def catalog(seed_path, linter, out):
    seed = relative(seed_path)
    lines, cells = read_seed(seed_path)
    clean = lint_files(linter, [Path(seed_path)])[Path(seed_path)]
    if clean:
        raise ValueError(f"{seed} must lint without diagnostics: {clean}")
    siblings = defaultdict(set)
    for cell in cells:
        siblings[cell.key].add(cell.value)
    records = []
    digest = seed_digest(seed)
    for cell in cells:
        if cell.key == "Ns":
            continue
        others = sorted(siblings[cell.key] - {cell.value})
        for op, new in operators(cell.value, others):
            records.append({
                "id": mutant_id(seed, cell.technique, cell.row, cell.column, new),
                "seed": seed, "seed_sha256": digest, "technique": cell.technique, "name": cell.name, "row": cell.row,
                "key": cell.key, "column": cell.column, "old": cell.value, "new": new, "op": op,
            })
    verdicts = lint_mutants(linter, records)
    for record in records:
        record["verdict"], record["codes"], _ = verdicts[record["id"]]
    write_jsonl(out, records)
    counts = Counter(r["verdict"] for r in records)
    print(f"{len(records)} mutants of {len(cells)} cells: " + ", ".join(f"{v} {counts[v]}" for v in VERDICTS))


def stratum(record):
    return f"{record['verdict']}|{record['technique']}"


def allocate(sizes, n):
    """Spread n draws over strata: one per stratum first (largest first), then proportionally."""
    take = {s: 0 for s in sizes}
    budget = min(n, sum(sizes.values()))
    for s in sorted(sizes, key=lambda s: (-sizes[s], s)):
        if budget and sizes[s]:
            take[s], budget = 1, budget - 1
    while budget:
        room = {s: sizes[s] - take[s] for s in sizes if sizes[s] > take[s]}
        total = sum(room.values())
        shares = {s: budget * room[s] / total for s in room}
        step = {s: min(room[s], math.floor(shares[s])) for s in room}
        if not sum(step.values()):
            best = max(room, key=lambda s: (shares[s], s))
            step = {best: 1}
        for s, k in step.items():
            take[s] += k
            budget -= k
    return take


def sample(catalog_path, label_paths, n, seed, out, split=None):
    """Draw unlabeled mutants: at least one per stratum, the rest in proportion to stratum size,
    and a simple random sample within each stratum, so N_s / n_s weights the estimate correctly."""
    labeled = {r["id"] for path in label_paths for r in read_jsonl(path)}
    groups = defaultdict(list)
    for record in read_jsonl(catalog_path):
        if record["id"] not in labeled and (split is None or split_of(record) == split):
            groups[stratum(record)].append(record)
    rng = random.Random(seed)
    chosen = []
    for s, k in sorted(allocate({s: len(g) for s, g in groups.items()}, n).items()):
        pool = sorted(groups[s], key=lambda r: r["id"])
        chosen += [dict(record, stratum=s, sampling=SAMPLING) for record in rng.sample(pool, k)]
    write_jsonl(out, chosen)
    print(f"sampled {len(chosen)} mutants from {len(groups)} strata into {out}")


def port(label_path, seed_path, out):
    """Carry labeled mutations over to another seed, such as the same settings in an older release's
    layout or for another device: the same technique, key, column and new value, at the row where
    that seed keeps the key. Keys the seed lacks are skipped. Each record keeps the split of its
    source label, so held-out mutations stay held out, and names it in ported_from."""
    seed = relative(seed_path)
    digest = seed_digest(seed)

    def places(cells):
        """Cells by technique, key and column; a key that repeats (CV's "vs.") keeps its order."""
        found = defaultdict(list)
        for cell in sorted(cells, key=lambda c: (c.technique, c.row)):
            found[(cell.technique, cell.key, cell.column)].append(cell)
        return found

    target = places(read_seed(seed_path)[1])
    sources = {}
    records, skipped = [], []
    for label in read_jsonl(label_path):
        check_seed(label)
        if label["seed"] not in sources:
            sources[label["seed"]] = places(read_seed(ROOT / label["seed"])[1])
        place = (label["technique"], label["key"], label["column"])
        rows = [c.row for c in sources[label["seed"]][place]]
        found = target.get(place, [])
        if not found:
            skipped.append(label["id"])
            continue
        if len(found) != len(rows) or found[0].name != label["name"]:
            raise ValueError(f"{label['id']}: {seed} keeps {label['key']} of technique {label['technique']} differently")
        cell = found[rows.index(label["row"])]
        if normalize(cell.value) != normalize(label["old"]):
            raise ValueError(f"{label['id']}: {seed} has {cell.value!r} at {label['key']}, not {label['old']!r}")
        records.append({
            "id": mutant_id(seed, cell.technique, cell.row, cell.column, label["new"]),
            "seed": seed, "seed_sha256": digest, "technique": cell.technique, "name": cell.name, "row": cell.row,
            "key": cell.key, "column": cell.column, "old": cell.value, "new": label["new"], "op": label["op"],
            "split": split_of(label), "ported_from": label["id"],
        })
    write_jsonl(out, records)
    print(f"ported {len(records)} mutants to {seed}" + (f"; skipped {', '.join(skipped)}" if skipped else ""))


def materialize(batch_path, folder):
    folder.mkdir(parents=True, exist_ok=False)
    seeds = {}
    rows = ["id\ttechnique\tname\tkey\tcolumn\told\tnew"]
    for record in read_jsonl(batch_path):
        check_seed(record)
        if record["seed"] not in seeds:
            seeds[record["seed"]] = read_seed(ROOT / record["seed"])
        lines, cells = seeds[record["seed"]]
        (folder / f"{record['id']}.mps").write_bytes(mutate(lines, find_cell(cells, record), record["new"]))
        rows.append("\t".join(str(record[k]) for k in ("id", "technique", "name", "key", "column", "old", "new")))
    (folder / "manifest.tsv").write_text("\n".join(rows) + "\n", encoding="utf-8")
    print(f"wrote {len(rows) - 1} mutants and manifest.tsv to {folder}")


def record_label(args):
    source = next((r for r in read_jsonl(args.source) if r["id"] == args.id), None)
    if source is None:
        raise ValueError(f"{args.id} is not in {args.source}")
    if args.labels.exists() and any(r["id"] == args.id for r in read_jsonl(args.labels)):
        raise ValueError(f"{args.id} is already labeled in {args.labels}")
    check_seed(source)
    label = {k: source[k] for k in ("id", "seed", "seed_sha256", "technique", "name", "row", "key", "column",
                                    "old", "new", "op")}
    for k in ("stratum", "sampling", "split", "ported_from"):  # a source label pinned to dev stays pinned
        if k in source:
            label[k] = source[k]
    side_effects = []
    if args.outcome == "rejected":
        label["native"], label["saved"] = "rejected", None
    else:
        if args.resaved is None:
            raise ValueError("an accepted mutant needs --resaved, the file EC-Lab saved")
        lines, cells = read_seed(ROOT / source["seed"])
        expected = {(c.technique, c.row, c.column): (c.key, c.value) for c in cells}
        expected[(source["technique"], source["row"], source["column"])] = (source["key"], source["new"])
        saved = {(c.technique, c.row, c.column): (c.key, c.value) for c in read_seed(args.resaved)[1]}
        target = (source["technique"], source["row"], source["column"])
        if saved.get(target, (None,))[0] != source["key"]:
            raise ValueError(f"{args.resaved}: row layout differs at {source['key']}")
        label["saved"] = saved[target][1]
        same = normalize(label["saved"]) == normalize(source["new"])
        label["native"] = "inactive" if args.inactive else "preserved" if same else "corrected"
        for place in sorted(set(expected) | set(saved)):
            before, after = expected.get(place), saved.get(place)
            if place != target and (before is None or after is None or before[0] != after[0]
                                    or normalize(before[1]) != normalize(after[1])):
                side_effects.append([*place, before, after])
    label.update(side_effects=side_effects, software=args.software, device=args.device,
                 observed=args.observed, note=args.note)
    if args.message:
        label["messages"] = args.message
    write_jsonl(args.labels, [label], mode="a")
    print(f"{label['id']}: {label['native']}" + (f" (saved {label['saved']})" if label["saved"] is not None else "")
          + (f", {len(side_effects)} other changed cells" if side_effects else ""))


# EC-Lab prints this for any file without a floating/grounded line, not about the changed cell.
UNRELATED_MESSAGES = ("no floating/grounded setting defined",)


def ingest(args):
    """Record each result that ec_lab_native.py wrote; skips mutants already labeled."""
    labeled = {r["id"] for r in read_jsonl(args.labels)} if args.labels.exists() else set()
    for result in read_jsonl(args.results / "results.jsonl"):
        if result["id"] in labeled:
            print(f"{result['id']}: already labeled, skipped")
            continue
        if result["outcome"] not in ("accepted", "rejected"):
            print(f"{result['id']}: {result['outcome']} ({result.get('error', '')}), skipped")
            continue
        if result.get("software", args.software) != args.software:
            raise ValueError(f"{result['id']}: observed with {result['software']}, not {args.software}")
        if result.get("device_type", "") not in args.device:
            raise ValueError(f"{result['id']}: observed on {result['device_type']}, not {args.device}")
        # Lines read "date time   device   text"; keep the text.
        # 11.72 has no Messages box, so its results carry no lines (null).
        messages = [re.split(r"\s{3,}", line, maxsplit=2)[-1] for line in result["messages"] or []]
        record_label(argparse.Namespace(
            source=args.batch, id=result["id"], outcome=result["outcome"], inactive=False,
            resaved=args.results / result["resaved"] if result["resaved"] else None,
            labels=args.labels, software=args.software, device=args.device, observed=args.observed,
            note=args.note, message=[m for m in messages if not any(u in m for u in UNRELATED_MESSAGES)]))
        labeled.add(result["id"])


def wilson(k, n, z=1.96):
    if not n:
        return None
    p, d = k / n, 1 + z * z / n
    center = (p + z * z / (2 * n)) / d
    half = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return max(0.0, center - half), min(1.0, center + half)


def outcome(native, lint, criterion):
    positives, predicted = CRITERIA[criterion]
    actual, guess = native in positives, lint in predicted
    return ("TP" if guess else "FN") if actual else ("FP" if guess else "TN")


def rates(counts):
    """Precision, recall and specificity as (k, n) pairs."""
    tp, fp, fn, tn = (counts.get(k, 0) for k in ("TP", "FP", "FN", "TN"))
    return {"precision": (tp, tp + fp), "recall": (tp, tp + fn), "specificity": (tn, tn + fp)}


def weights(rows, population):
    """How many catalog mutants each label stands for (Horvitz-Thompson).

    A label from `sample` stands for (N_s - c_s) / n_s mutants of its stratum: n_s counts those
    labels and c_s the stratum's labels chosen any other way. Labels chosen otherwise stand for
    themselves; `sample` never draws a labeled mutant, so they lie outside the random draws."""
    drawn = Counter(r["stratum"] for r in rows if r.get("sampling") == SAMPLING)
    fixed = Counter(r["stratum"] for r in rows if r.get("sampling") != SAMPLING)
    return [(population[r["stratum"]] - fixed[r["stratum"]]) / drawn[r["stratum"]]
            if r.get("sampling") == SAMPLING else 1 for r in rows]


def weighted(rows, population, criterion):
    totals = Counter()
    for r, weight in zip(rows, weights(rows, population)):
        totals[outcome(r["native"], r["lint"], criterion)] += weight
    return totals


def holdout_population(catalog_records, labels):
    """Held-out mutants per stratum. A held-out mutant whose label is pinned to dev (a hand-picked
    case) is neither drawn nor estimated, so it is left out."""
    elsewhere = {r["id"] for r in labels if split_of(r) != "holdout"}
    return Counter(stratum(r) for r in catalog_records if split_of(r) == "holdout" and r["id"] not in elsewhere)


def covered(rows, population):
    """Held-out mutants the estimate speaks for: whole strata with random draws, else the labels."""
    drawn = {r["stratum"] for r in rows if r.get("sampling") == SAMPLING}
    fixed = Counter(r["stratum"] for r in rows if r.get("sampling") != SAMPLING)
    return sum(population[s] for s in drawn) + sum(k for s, k in fixed.items() if s not in drawn)


def ratio(totals, metric):
    k, n = rates(totals)[metric]
    return k / n if n else None


def bootstrap(rows, population, criterion, metric, reps, seed=0):
    """Percentile interval from resampling the random draws within strata, weights held fixed.

    A stratum with one draw has no spread of its own, so such strata are pooled by verdict;
    otherwise many small strata would make the interval too narrow."""
    drawn = Counter(r["stratum"] for r in rows if r.get("sampling") == SAMPLING)
    groups, fixed = defaultdict(list), []
    for r, weight in zip(rows, weights(rows, population)):
        if r.get("sampling") != SAMPLING:
            fixed.append((r, weight))
        else:
            groups[r["stratum"] if drawn[r["stratum"]] > 1 else r["stratum"].split("|")[0]].append((r, weight))
    rng = random.Random(seed)
    values = []
    for _ in range(reps):
        totals = Counter()
        for r, weight in fixed + [rng.choice(g) for g in groups.values() for _ in g]:
            totals[outcome(r["native"], r["lint"], criterion)] += weight
        value = ratio(totals, metric)
        if value is not None:
            values.append(value)
    if not values:
        return None
    values.sort()
    return values[int(0.025 * (len(values) - 1))], values[int(0.975 * (len(values) - 1))]


def fmt(value, interval):
    if value is None:
        return "n/a"
    return f"{value:.2f}" + (f" [{interval[0]:.2f}, {interval[1]:.2f}]" if interval else "")


def score(args):
    labels = [r for path in args.labels for r in read_jsonl(path)]
    repeated = [i for i, k in Counter(r["id"] for r in labels).items() if k > 1]
    if repeated:
        raise ValueError(f"labeled more than once: {', '.join(repeated)}")
    for r in labels:
        check_seed(r)
    linted = lint_mutants(args.linter, labels)
    for r in labels:
        r["lint"], r["lint_codes"], r["at_row"] = linted[r["id"]]
    population = None
    if args.catalog:
        population = holdout_population(read_jsonl(args.catalog), labels)
    status = 0
    for split in ("holdout", "dev"):
        rows = [r for r in labels if split_of(r) == split]
        print(f"== {split}: {len(rows)} labels")
        if not rows:
            continue
        table = Counter((r["lint"], r["native"]) for r in rows)
        print("  lint \\ EC-Lab  " + "".join(f"{n:>11}" for n in NATIVE))
        for v in VERDICTS:
            print(f"  {v:<14} " + "".join(f"{table[(v, n)]:>11}" for n in NATIVE))
        for criterion in CRITERIA:
            counts = Counter(outcome(r["native"], r["lint"], criterion) for r in rows)
            parts = " ".join(f"{k} {counts[k]}" for k in ("TP", "FP", "FN", "TN"))
            shown = "  ".join(f"{m} {fmt(k / n if n else None, wilson(k, n))}" for m, (k, n) in rates(counts).items())
            print(f"  {criterion:<9} {parts}  {shown}")
        positives = [r for r in rows if r["lint"] != "pass"]
        if positives:
            print(f"  diagnostic on the mutated row: {sum(r['at_row'] for r in positives)}/{len(positives)}")
        if split == "holdout" and population:
            design = [r for r in rows if r.get("stratum") in population]
            random_draws = sum(r.get("sampling") == SAMPLING for r in design)
            share, total = covered(design, population), sum(population.values())
            print(f"  catalog estimate from {random_draws} random draws and {len(design) - random_draws} other "
                  f"labels; it covers {share}/{total} held-out mutants ({100 * share / total:.0f}%)")
            for criterion in CRITERIA:
                totals = weighted(design, population, criterion)
                shown = "  ".join(
                    f"{m} {fmt(ratio(totals, m), bootstrap(design, population, criterion, m, args.bootstrap))}"
                    for m in ("precision", "recall", "specificity"))
                print(f"  {criterion:<9} {shown}")
        for r in rows:
            verdicts = {c: outcome(r["native"], r["lint"], c) for c in CRITERIA}
            if not any(v in ("FP", "FN") for v in verdicts.values()):
                continue
            # Dev disagreements are regressions to fix; held-out ones stay unread unless asked.
            if split == "dev":
                status = 1
            if split == "dev" or args.show_holdout:
                saved = f" saved {r['saved']!r}" if r.get("saved") is not None else ""
                print(f"  {r['id']} {verdicts['accept']}/{verdicts['preserve']}: technique {r['technique']} "
                      f"{r['key']}[{r['column']}] {r['old']!r} -> {r['new']!r}; EC-Lab {r['native']}{saved}; "
                      f"lint {r['lint']} {' '.join(r['lint_codes'])}")
    return status


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    p = modes.add_parser("catalog", help="list every single-cell mutant of a seed with its linter verdict")
    p.add_argument("seed", type=Path)
    p.add_argument("out", type=Path)
    p.add_argument("--linter", type=Path, required=True)
    p = modes.add_parser("sample", help="draw unlabeled mutants, stratified by frozen verdict and technique")
    p.add_argument("catalog", type=Path)
    p.add_argument("out", type=Path)
    p.add_argument("-n", type=int, required=True)
    p.add_argument("--labels", type=Path, nargs="*", default=[])
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--split", choices=("dev", "holdout"), help="draw only from this split")
    p = modes.add_parser("port", help="carry labeled mutations over to another seed with the same techniques")
    p.add_argument("labels", type=Path, help="labels whose mutations to carry over")
    p.add_argument("seed", type=Path, help="seed in another release's layout or for another device")
    p.add_argument("out", type=Path, help="batch to write, for materialize and ingest")
    p = modes.add_parser("materialize", help="write a batch's mutant files and manifest.tsv")
    p.add_argument("batch", type=Path)
    p.add_argument("folder", type=Path)


    def observation(p):
        p.add_argument("--labels", type=Path, required=True)
        p.add_argument("--software", required=True)
        p.add_argument("--device", required=True)
        p.add_argument("--observed", required=True, help="date of the observation, YYYY-MM-DD")
        p.add_argument("--note", default="")

    p = modes.add_parser("record", help="append EC-Lab's outcome for one mutant to a label file")
    p.add_argument("source", type=Path, help="batch or catalog that defines the mutant")
    p.add_argument("id")
    p.add_argument("outcome", choices=("accepted", "rejected"))
    p.add_argument("--resaved", type=Path, help="the file EC-Lab saved after Accept")
    p.add_argument("--inactive", action="store_true", help="the cell is not used by the active settings")
    p.add_argument("--message", action="append", default=[], help="what EC-Lab reported (repeatable)")
    observation(p)
    p = modes.add_parser("ingest", help="record every result ec_lab_native.py wrote for a batch")
    p.add_argument("batch", type=Path, help="batch the results come from")
    p.add_argument("results", type=Path, help="folder holding results.jsonl and the re-saved files")
    observation(p)
    p = modes.add_parser("score", help="tabulate the current linter against EC-Lab labels")
    p.add_argument("labels", type=Path, nargs="+")
    p.add_argument("--linter", type=Path, required=True)
    p.add_argument("--catalog", type=Path, help="catalog whose held-out strata the estimate covers")
    p.add_argument("--bootstrap", type=int, default=2000)
    p.add_argument("--show-holdout", action="store_true", help="also list held-out disagreements")
    args = parser.parse_args()
    try:
        if args.mode == "catalog":
            catalog(args.seed, args.linter.resolve(), args.out)
        elif args.mode == "sample":
            sample(args.catalog, args.labels, args.n, args.seed, args.out, args.split)
        elif args.mode == "port":
            port(args.labels, args.seed, args.out)
        elif args.mode == "materialize":
            materialize(args.batch, args.folder)
        elif args.mode == "record":
            record_label(args)
        elif args.mode == "ingest":
            ingest(args)
        else:
            args.linter = args.linter.resolve()
            return score(args)
    except (OSError, ValueError, KeyError) as e:
        parser.exit(2, f"mutants: {e}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
