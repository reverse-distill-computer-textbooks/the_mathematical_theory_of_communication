# Lab · A better compressor can miss the edge cases

This modern example links Shannon’s entropy and lossless coding discussion to Weaver’s distinction between accurately delivering symbols and obtaining the desired result from them. It uses two hand-written binary probability models, not LLM measurements.

## Compare three scores on one sequence

Use 14 ordinary labels of 0, a reset label of 0, and a wrap label of 1. Both encoder and decoder know the ordered contexts and the fixed model. For ordinary, reset, and wrap contexts respectively, model A assigns P(0) = (15, 4, 12)/16 and B assigns P(0) = (12, 12, 4)/16. The standalone decision picks the larger probability. Decisions and decoding are separate: the decoder also receives the bits that disambiguate the entire message.

| Fixture | Model | Ideal bits, −Σ log₂ P(label) | Actual payload bits | Correct edge decisions |
| --- | --- | ---: | ---: | ---: |
| 14 ordinary, 2 edge | A | 5.303532 | 6 | 0 / 2 |
| 14 ordinary, 2 edge | B | 6.640600 | 8 | 2 / 2 |
| 13 ordinary, 3 edge | A | 7.210422 | 8 | 0 / 3 |
| 13 ordinary, 3 edge | B | 6.640600 | 7 | 3 / 3 |

A spends fewer ideal bits on the original mix and has the shorter actual bitstream, yet B makes the reset and wrap decisions correctly. Replace an ordinary 0 with a second wrap 1 at the end and the compression ranking flips. The linear average of the ideal losses makes the crossover explicit: A saves log₂(15/12) bits on each normal label and loses log₂(12/4) bits on each edge label. Equality is at an edge fraction of about 16.88%. The finite bit counts need not switch at exactly that fraction.

## Derive, encode, decode

Start with the interval [0,1), and split it into label-0 and label-1 intervals in the ratios predicted by the current context. Retain the matching interval and continue. The length of the final interval is exactly the product of the assigned label probabilities. Choose the shortest binary prefix whose full dyadic cell lies inside the final interval. For a prefix of length b representing integer k, the cell is [k/2ᵇ,(k+1)/2ᵇ). The decoder walks the same partitions with the cell’s left endpoint and recovers the chosen message exactly.

The teaching code uses integer arithmetic on the grid 2^(4n), because the input probabilities are in sixteenths and at most n=16 subdivisions occur. At each split there are enough remaining factors of 16 to represent the new endpoints exactly. A dyadic cell fully inside the final interval cannot be wider than that interval. Conversely, any interval of length at least twice a cell width contains a cell of that width; choosing the first width with that property requires fewer than two extra bits beyond the ideal length. Alignment within the dyadic grid explains why B’s ideal length stays fixed but its payload changes from 8 to 7 bits. Models, contexts, length framing, and other shared information are excluded from payload counts; these numbers are not full compressed file sizes.

- [Python implementation](../examples/interval_code.py) and [Python tests](../tests/test_interval_code.py)
- [Rust implementation and tests](../examples/interval_code.rs)

```sh
python3 examples/interval_code.py
python3 -m unittest discover -s tests -v
rustc --edition=2021 examples/interval_code.rs -o /tmp/shannon-interval
/tmp/shannon-interval
rustc -O --edition=2021 --test examples/interval_code.rs -o /tmp/shannon-interval-test
/tmp/shannon-interval-test
```

The Python and Rust tests each check all 65,536 binary sequences under both models, verify dyadic containment and length bounds, and confirm that no coarser cell fits. The table demonstrates that average predictive loss, integer payload size, and task accuracy are different quantities. It does not show what causes a real model’s measured loss.
