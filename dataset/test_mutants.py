"""Checks for the mutant catalog, sampling and scoring arithmetic. Run: python3 -m unittest discover dataset"""
import sys
import unittest
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mutants  # noqa: E402

SEED = mutants.ROOT / "dataset" / "vmp300" / "linked.mps"


class SeedTests(unittest.TestCase):
    def setUp(self):
        self.lines, self.cells = mutants.read_seed(SEED)

    def test_cells_follow_the_linter_layout(self):
        self.assertEqual(len({c.technique for c in self.cells}), 13)
        mb = [c for c in self.cells if c.name == "Modulo Bat" and c.key == "ctrl_type"]
        self.assertEqual([c.value for c in mb], ["CC-CV", "PEIS"])
        (loop,) = [c for c in self.cells if c.key == "goto Ne"]
        self.assertEqual((loop.value, loop.table), ("12", False))

    def test_mutation_changes_one_field(self):
        cell = next(c for c in self.cells if c.key == "lim1_value_unit" and c.column == 1)
        data = mutants.mutate(self.lines, cell, "mA")
        changed = data.split(b"\r\n")
        self.assertEqual(len(changed), len(self.lines))
        self.assertEqual([i for i, (a, b) in enumerate(zip(self.lines, changed)) if a != b], [cell.line])
        self.assertEqual(len(changed[cell.line]), len(self.lines[cell.line]))
        place = (cell.technique, cell.row, cell.column)
        (after,) = [c for c in mutants.read_seed_bytes(data)[1] if (c.technique, c.row, c.column) == place]
        self.assertEqual(after.value, "mA")
        with self.assertRaises(ValueError):
            mutants.mutate(self.lines, cell, "x" * 21)


class SkillExampleTests(unittest.TestCase):
    def test_native_example_renders_the_seed(self):
        """The skill's all-technique example is the native seed in writer form."""
        import importlib.util
        import json
        skill = mutants.ROOT / "skills" / "biologic-mps"
        spec = importlib.util.spec_from_file_location("write_mps", skill / "scripts" / "write_mps.py")
        writer = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(writer)
        example = json.loads((skill / "examples" / "native-techniques-11.62.json").read_text(encoding="utf-8"))
        _, rendered = mutants.read_seed_bytes(writer.render(example))
        _, seed = mutants.read_seed(SEED)
        cells = lambda cs: [(c.technique, c.name, c.key, c.column, c.value) for c in cs]  # noqa: E731
        self.assertEqual(cells(rendered), cells(seed))


class OperatorTests(unittest.TestCase):
    def kinds(self, value, siblings=()):
        return dict((op, new) for op, new in mutants.operators(value, list(siblings)))

    def test_numbers(self):
        ops = self.kinds("3.550")
        self.assertEqual(ops["negate"], "-3.550")
        self.assertEqual(ops["plus-sign"], "+3.550")
        self.assertEqual(ops["comma"], "3,550")
        self.assertNotIn("zero", self.kinds("0.000"))
        self.assertEqual(self.kinds("-5.000")["negate"], "5.000")

    def test_durations_units_and_text(self):
        self.assertEqual(self.kinds("0:05:00.000")["minutes-60"], "0:60:00.000")
        self.assertEqual(self.kinds("kHz")["unit-same"], "Hz")
        self.assertEqual(self.kinds("kHz")["unit-foreign"], "mA")
        self.assertEqual(self.kinds("mA")["unit-foreign"], "Hz")
        self.assertEqual(self.kinds("> 0", ["< 0"])["sibling"], "< 0")
        self.assertNotIn("text", self.kinds("abc"))

    def test_normalized_equivalence(self):
        self.assertEqual(mutants.normalize("+12"), mutants.normalize("12"))
        self.assertEqual(mutants.normalize("1,25"), mutants.normalize("1.250"))
        self.assertEqual(mutants.normalize("0:01:00"), mutants.normalize("0:00:60.000"))
        self.assertNotEqual(mutants.normalize("h"), mutants.normalize("s"))
        self.assertEqual(mutants.normalize("\u00b5A"), mutants.normalize("uA"))
        self.assertEqual(mutants.normalize("\u03bcA"), mutants.normalize("uA"))
        self.assertNotEqual(mutants.normalize("uA"), mutants.normalize("mA"))


class SamplingTests(unittest.TestCase):
    def test_identity_and_split_are_stable(self):
        a = mutants.mutant_id("seed.mps", 12, 30, 1, "mA")
        self.assertEqual(a, mutants.mutant_id("seed.mps", 12, 30, 1, "mA"))
        self.assertNotEqual(a, mutants.mutant_id("seed.mps", 12, 30, 0, "mA"))
        self.assertEqual(mutants.split_of({"id": a, "split": "dev"}), "dev")
        ids = [mutants.mutant_id("s", 1, r, 0, "x") for r in range(2000)]
        share = sum(mutants.split_of({"id": i}) == "holdout" for i in ids) / len(ids)
        self.assertAlmostEqual(share, mutants.HOLDOUT_PERCENT / 100, delta=0.04)

    def test_allocation(self):
        sizes = {"a": 100, "b": 10, "c": 1, "d": 0}
        take = mutants.allocate(sizes, 20)
        self.assertEqual(sum(take.values()), 20)
        self.assertTrue(all(take[s] <= sizes[s] for s in sizes))
        self.assertEqual((take["c"], take["d"]), (1, 0))
        self.assertGreater(take["a"], take["b"])
        self.assertEqual(sum(mutants.allocate(sizes, 500).values()), 111)
        self.assertEqual(sum(mutants.allocate(sizes, 2).values()), 2)

    def test_sample_draws_within_strata(self):
        import tempfile

        records = [{"id": f"{i:012x}", "verdict": "pass" if i % 4 else "error", "technique": 1 + i % 2,
                    "op": "text" if i % 3 else "empty"} for i in range(400)]
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            mutants.write_jsonl(tmp / "catalog.jsonl", records)
            mutants.write_jsonl(tmp / "labels.jsonl", records[:5])
            mutants.sample(tmp / "catalog.jsonl", [tmp / "labels.jsonl"], 30, 7, tmp / "batch.jsonl", "holdout")
            batch = mutants.read_jsonl(tmp / "batch.jsonl")
        self.assertEqual(len(batch), 30)
        self.assertTrue(all(r["sampling"] == mutants.SAMPLING and mutants.split_of(r) == "holdout" for r in batch))
        self.assertFalse({r["id"] for r in batch} & {r["id"] for r in records[:5]})
        pool = [r for r in records[5:] if mutants.split_of(r) == "holdout"]
        sizes = {s: sum(mutants.stratum(r) == s for r in pool) for s in {mutants.stratum(r) for r in pool}}
        self.assertEqual({s: sum(r["stratum"] == s for r in batch) for s in sizes}, mutants.allocate(sizes, 30))


class ScoringTests(unittest.TestCase):
    def test_outcomes_by_criterion(self):
        self.assertEqual(mutants.outcome("corrected", "warning", "accept"), "TN")
        self.assertEqual(mutants.outcome("corrected", "warning", "preserve"), "TP")
        self.assertEqual(mutants.outcome("corrected", "error", "accept"), "FP")
        self.assertEqual(mutants.outcome("inactive", "warning", "preserve"), "FP")
        self.assertEqual(mutants.outcome("rejected", "pass", "accept"), "FN")

    def test_weighted_estimate(self):
        population = {"pass|1": 100, "error|1": 10, "pass|2": 50}
        drawn = mutants.SAMPLING
        rows = [
            {"stratum": "pass|1", "native": "rejected", "lint": "pass", "sampling": drawn},
            {"stratum": "pass|1", "native": "preserved", "lint": "pass", "sampling": drawn},
            {"stratum": "error|1", "native": "rejected", "lint": "error", "sampling": drawn},
        ]
        totals = mutants.weighted(rows, population, "accept")
        self.assertEqual((totals["FN"], totals["TN"], totals["TP"]), (50, 50, 10))
        self.assertAlmostEqual(mutants.ratio(totals, "recall"), 10 / 60)
        self.assertEqual(mutants.covered(rows, population), 110)
        low, high = mutants.bootstrap(rows, population, "accept", "recall", 200)
        self.assertLessEqual(low, high)
        # Labels chosen otherwise count once and leave the rest of their stratum to the draws.
        rows += [{"stratum": "pass|1", "native": "rejected", "lint": "error"},
                 {"stratum": "pass|2", "native": "preserved", "lint": "pass"}]
        totals = mutants.weighted(rows, population, "accept")
        self.assertEqual((totals["FN"], totals["TN"], totals["TP"]), (49.5, 50.5, 11))
        self.assertEqual(mutants.covered(rows, population), 111)

    def test_single_draw_strata_still_vary(self):
        population = {"error|1": 10, "error|2": 10, "pass|1": 100}
        drawn = mutants.SAMPLING
        rows = [{"stratum": "error|1", "native": "rejected", "lint": "error", "sampling": drawn},
                {"stratum": "error|2", "native": "preserved", "lint": "error", "sampling": drawn},
                {"stratum": "pass|1", "native": "preserved", "lint": "pass", "sampling": drawn},
                {"stratum": "pass|1", "native": "rejected", "lint": "pass", "sampling": drawn}]
        self.assertAlmostEqual(mutants.ratio(mutants.weighted(rows, population, "accept"), "precision"), 0.5)
        low, high = mutants.bootstrap(rows, population, "accept", "precision", 400)
        self.assertLess(low, 0.5)
        self.assertGreater(high, 0.5)

    def test_population_leaves_out_pinned_labels(self):
        ids = [i for i in (mutants.mutant_id("s", 1, r, 0, "x") for r in range(50))
               if mutants.split_of({"id": i}) == "holdout"][:3]
        catalog = [{"id": i, "verdict": "pass", "technique": 1} for i in ids]
        labels = [{"id": ids[0], "split": "dev"}, {"id": ids[1]}]
        self.assertEqual(mutants.holdout_population(catalog, labels), {"pass|1": 2})

    def test_wilson(self):
        low, high = mutants.wilson(0, 10)
        self.assertEqual(low, 0.0)
        self.assertAlmostEqual(high, 0.2775, places=3)
        self.assertIsNone(mutants.wilson(0, 0))


class IngestTests(unittest.TestCase):
    def test_results_become_labels(self):
        import json
        import tempfile

        lines, cells = mutants.read_seed(SEED)
        cell = next(c for c in cells if c.key == "lim1_value_unit" and c.column == 1)
        record = {"id": "", "seed": mutants.relative(SEED), "seed_sha256": mutants.seed_digest(mutants.relative(SEED)),
                  "technique": cell.technique, "name": cell.name,
                  "row": cell.row, "key": cell.key, "column": cell.column, "old": cell.value, "op": "unit-same"}
        batch = [dict(record, id="a" * 12, new="mA"), dict(record, id="b" * 12, new="abc", split="dev"),
                 dict(record, id="c" * 12, new="uA"), dict(record, id="d" * 12, new="0")]
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            mutants.write_jsonl(tmp / "batch.jsonl", batch)
            (tmp / "r-a.mps").write_bytes(mutants.mutate(lines, cell, "s"))
            results = [
                {"id": "a" * 12, "outcome": "accepted", "resaved": "r-a.mps",
                 "messages": ["12/08/26 16:39:30   VMP-300-virtual   Note: no floating/grounded setting "
                              "defined into input file. The floating mode will be forced.",
                              "12/08/26 16:39:30   VMP-300-virtual   Force it and continue ?"]},
                {"id": "b" * 12, "outcome": "rejected", "resaved": None,
                 "messages": ["12/08/26 16:39:08   VMP-300-virtual   Time limit cannot be negative or null !"]},
                {"id": "c" * 12, "outcome": "error", "resaved": None, "messages": [], "error": "timed out"},
                # EC-Lab 11.50 did not read the file (LoadSettings returned 0).
                {"id": "c" * 12, "outcome": "not_loaded", "resaved": None, "messages": []},
                # EC-Lab 11.72 without its Messages box shown: no lines were read.
                {"id": "d" * 12, "outcome": "rejected", "resaved": None, "messages": None},
            ]
            (tmp / "results.jsonl").write_text("".join(json.dumps(r) + "\n" for r in results))
            args = mutants.argparse.Namespace(batch=tmp / "batch.jsonl", results=tmp, labels=tmp / "labels.jsonl",
                                              software="EC-Lab", device="VMP-300", observed="2026-12-08", note="")
            mutants.ingest(args)
            mutants.ingest(args)  # a second run adds nothing
            labels = mutants.read_jsonl(tmp / "labels.jsonl")
        self.assertEqual([(r["id"][0], r["native"], r["saved"]) for r in labels],
                         [("a", "corrected", "s"), ("b", "rejected", None), ("d", "rejected", None)])
        self.assertEqual(labels[0]["messages"], ["Force it and continue ?"])
        self.assertEqual(labels[1]["messages"], ["Time limit cannot be negative or null !"])
        self.assertNotIn("messages", labels[2])
        self.assertEqual(labels[0]["seed_sha256"], record["seed_sha256"])
        # A label pinned to dev stays pinned when it is observed again (e.g. on another release).
        self.assertEqual([r.get("split") for r in labels], [None, "dev", None])

    def test_results_from_other_software_are_refused(self):
        import json
        import tempfile

        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            mutants.write_jsonl(tmp / "batch.jsonl", [])
            result = {"id": "e" * 12, "outcome": "rejected", "resaved": None, "messages": [],
                      "software": "EC-Lab 11.72.4", "device_type": "VMP3"}
            (tmp / "results.jsonl").write_text(json.dumps(result) + "\n")
            args = mutants.argparse.Namespace(batch=tmp / "batch.jsonl", results=tmp, labels=tmp / "labels.jsonl",
                                              software="EC-Lab 11.62.9", device="VMP-300 (virtual)",
                                              observed="2026-12-08", note="")
            with self.assertRaisesRegex(ValueError, "observed with EC-Lab 11.72.4"):
                mutants.ingest(args)
            args.software = "EC-Lab 11.72.4"
            with self.assertRaisesRegex(ValueError, "observed on VMP3"):
                mutants.ingest(args)

    def test_changed_seed_is_refused(self):
        record = {"id": "d" * 12, "seed": mutants.relative(SEED), "seed_sha256": "0" * 64}
        with self.assertRaisesRegex(ValueError, "changed since"):
            mutants.check_seed(record)
        with self.assertRaisesRegex(ValueError, "no seed_sha256"):
            mutants.check_seed({"id": "e" * 12, "seed": mutants.relative(SEED)})


class PortTests(unittest.TestCase):
    SEED_1150 = mutants.ROOT / "dataset" / "ec-lab-11.50" / "vmp3-linked.mps"

    def label(self, cells, key, column=0, occurrence=0, new="abc", **extra):
        """A label on the `occurrence`-th row named `key` of the first technique that has that many."""
        rows = defaultdict(list)
        for c in cells:
            if c.key == key and c.column == column:
                rows[c.technique].append(c)
        cell = next(found[occurrence] for _, found in sorted(rows.items()) if len(found) > occurrence)
        seed = mutants.relative(SEED)
        return dict({"id": mutants.mutant_id(seed, cell.technique, cell.row, cell.column, new), "seed": seed,
                     "seed_sha256": mutants.seed_digest(seed), "technique": cell.technique, "name": cell.name,
                     "row": cell.row, "key": cell.key, "column": cell.column, "old": cell.value, "new": new,
                     "op": "text"}, **extra)

    def test_mutations_follow_their_keys(self):
        import tempfile

        _, cells = mutants.read_seed(SEED)
        _, target = mutants.read_seed(self.SEED_1150)
        labels = [
            self.label(cells, "lim1_action", column=1, split="dev"),  # one row up: 11.50 has no Qprev_pct
            self.label(cells, "vs.", occurrence=1),  # CV saves several "vs." rows
            self.label(cells, "lim1_Qprev_pct", column=1),  # 11.50 has no such row
        ]
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "port.jsonl"
            mutants.write_jsonl(Path(tmp) / "labels.jsonl", labels)
            mutants.port(Path(tmp) / "labels.jsonl", self.SEED_1150, out)
            ported = mutants.read_jsonl(out)
        self.assertEqual([r["ported_from"] for r in ported], [labels[0]["id"], labels[1]["id"]])
        action, vs = ported
        self.assertEqual((action["row"], action["key"], action["split"]), (labels[0]["row"] - 1, "lim1_action", "dev"))
        self.assertEqual(vs["split"], mutants.split_of(labels[1]))
        self.assertEqual(vs["row"], [c.row for c in target if c.key == "vs." and c.technique == vs["technique"]][1])
        for record in ported:
            self.assertEqual(mutants.find_cell(target, record).value, record["old"])
            self.assertEqual(record["seed"], mutants.relative(self.SEED_1150))
            self.assertEqual(record["id"], mutants.mutant_id(record["seed"], record["technique"], record["row"],
                                                             record["column"], record["new"]))


if __name__ == "__main__":
    unittest.main()
