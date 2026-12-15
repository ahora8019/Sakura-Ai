import math
import unittest

from gru24 import CLASSES, PARAMS, Gru24, make_rows, target


class Gru24ContractTests(unittest.TestCase):
    def test_architecture_has_exact_gru24_parameter_count(self):
        self.assertEqual(PARAMS, 2574)
        self.assertEqual(len(Gru24(42).p), 2574)

    def test_seeded_initialization_is_deterministic(self):
        self.assertEqual(Gru24(42).p, Gru24(42).p)
        self.assertNotEqual(Gru24(42).p, Gru24(43).p)

    def test_probabilities_are_finite_and_normalized(self):
        model = Gru24(42)
        for row in make_rows():
            probs = model.probabilities(row)
            self.assertEqual(len(probs), CLASSES)
            self.assertTrue(all(math.isfinite(x) and 0.0 <= x <= 1.0 for x in probs))
            self.assertAlmostEqual(sum(probs), 1.0, places=12)

    def test_training_update_changes_parameters_and_keeps_them_finite(self):
        model = Gru24(42)
        before = model.p[:]
        model.train_batch(make_rows()[:8])
        self.assertEqual(model.steps, 1)
        self.assertNotEqual(before, model.p)
        self.assertTrue(all(math.isfinite(x) for x in model.p))

    def test_task_targets_match_reference_examples(self):
        self.assertEqual(target(0, [1, 2, 3]), 6)
        self.assertEqual(target(1, [5, 2, 4]), 7)
        self.assertEqual(target(2, [1, 2, 3]), 6)

    def test_rejects_invalid_sequence(self):
        with self.assertRaises(ValueError):
            Gru24(1).probabilities((0, [1, 2], 3))


if __name__ == "__main__":
    unittest.main()
