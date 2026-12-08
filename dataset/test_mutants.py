"""Checks for the mutant catalog, sampling and scoring arithmetic. Run: python3 -m unittest discover dataset"""
import sys
import unittest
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


class ScoringTests(unittest.TestCase):
    def test_outcomes_by_criterion(self):
        self.assertEqual(mutants.outcome("corrected", "warning", "accept"), "TN")
        self.assertEqual(mutants.outcome("corrected", "warning", "preserve"), "TP")
        self.assertEqual(mutants.outcome("corrected", "error", "accept"), "FP")
        self.assertEqual(mutants.outcome("inactive", "warning", "preserve"), "FP")
        self.assertEqual(mutants.outcome("rejected", "pass", "accept"), "FN")

    def test_weighted_estimate(self):
        population = {"pass|1": 100, "error|1": 10}
        rows = [
            {"stratum": "pass|1", "native": "rejected", "lint": "pass"},
            {"stratum": "pass|1", "native": "preserved", "lint": "pass"},
            {"stratum": "error|1", "native": "rejected", "lint": "error"},
        ]
        totals = mutants.weighted(rows, population, "accept")
        self.assertEqual((totals["FN"], totals["TN"], totals["TP"]), (50, 50, 10))
        self.assertAlmostEqual(mutants.ratio(totals, "recall"), 10 / 60)
        low, high = mutants.bootstrap(rows, population, "accept", "recall", 200)
        self.assertLessEqual(low, high)

    def test_wilson(self):
        low, high = mutants.wilson(0, 10)
        self.assertEqual(low, 0.0)
        self.assertAlmostEqual(high, 0.2775, places=3)
        self.assertIsNone(mutants.wilson(0, 0))


if __name__ == "__main__":
    unittest.main()
