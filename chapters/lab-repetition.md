# Lab · Repetition is not capacity-achieving

A binary symmetric channel flips bits independently with probability p. For 0 ≤ p ≤ 1/2 and equally likely messages, encode by sending either n copies of 0 or n copies of 1. Decode by majority vote for odd n; a block error needs at least (n+1)/2 flips. Its probability is a binomial upper tail.

## Separate a limit from an example

For input probability P(X=1)=q, the output-1 probability is p+q(1−2p), so mutual information is h₂(p+q(1−2p))−h₂(p). This is maximized at q=1/2 and gives capacity 1−h₂(p) bits per use. At p=1/2 every input law gives zero.

When p=0.1, capacity is 0.531004 bits/use. Three copies decrease error from 0.1 to 0.028, but the rate falls from 1 to 1/3. Five copies give error 0.008560 at rate 1/5. Letting n grow drives error to zero at a rate of information that also goes to zero. The noisy-channel coding theorem is stronger: suitable code families can maintain a positive rate below capacity while their block error vanishes. It does not guarantee small error for every such code.

## Reproduce the comparison

- [Python implementation](../examples/repetition.py) and [Python tests](../tests/test_repetition.py)
- [Rust implementation and tests](../examples/repetition.rs)

Each suite checks the binomial calculation against explicit enumeration of weighted noise strings for 105 parameter combinations. The result assumes independent flips; the same binomial tail need not apply to correlated bursts.
