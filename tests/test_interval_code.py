from math import log2
from unittest import TestCase

from examples.interval_code import BITS, CONTEXTS, MODELS, decode, encode, interval, probabilities


class CodeTest(TestCase):
    def test_exhaustive(self):
        for model in MODELS.values():
            probs = probabilities(CONTEXTS, model)
            for word in range(1 << 16):
                bits = tuple((word >> i) & 1 for i in range(16))
                code, width = payload = encode(CONTEXTS, bits, model)
                self.assertEqual(decode(CONTEXTS, payload, model), bits)
                lo, hi, d = interval(probs, bits)
                step = d >> width
                self.assertTrue(lo <= code * step < (code + 1) * step <= hi)
                ideal = -log2((hi - lo) / d)
                self.assertTrue(ideal - 1e-9 <= width < ideal + 2 + 1e-9)
                if width > 0:
                    bigger = 2 * step
                    self.assertGreater(((lo + bigger - 1) // bigger + 1) * bigger, hi)

    def test_mix_flip_and_invalid_payload(self):
        reweighted = CONTEXTS[1:] + (2,), BITS[1:] + (1,)
        self.assertEqual(encode(CONTEXTS, BITS, MODELS["A"]), (5, 6))
        self.assertEqual(encode(CONTEXTS, BITS, MODELS["B"]), (1, 8))
        self.assertEqual(encode(*reweighted, MODELS["A"]), (26, 8))
        self.assertEqual(encode(*reweighted, MODELS["B"]), (1, 7))
        self.assertEqual(encode((), (), MODELS["A"]), (0, 0))
        self.assertEqual(decode((), (0, 0), MODELS["A"]), ())
        with self.assertRaises(ValueError):
            decode((0,), (0, 0), MODELS["A"])
