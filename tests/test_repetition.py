from itertools import product
from math import prod
from unittest import TestCase
from examples.repetition import majority_error

class Repetition(TestCase):
    def test_agrees_with_weighted_paths(self):
        for n in (1,3,5,7,9):
            for i in range(21):
                p = i/40
                expected = sum(prod(p if b else 1-p for b in path)
                               for path in product((0,1), repeat=n) if sum(path) > n//2)
                self.assertAlmostEqual(majority_error(n,p),expected,13)
        with self.assertRaises(ValueError):
            majority_error(2,0.1)
