"""Compare ideal length, exact finite payload, and edge decisions."""

from math import log2

MODELS = {"A": (15, 4, 12), "B": (12, 12, 4)}  # P(0)*16: normal, reset, wrap
CONTEXTS = (0,) * 14 + (1, 2)
BITS = (0,) * 15 + (1,)


def probabilities(contexts, model):
    if len(contexts) > 16 or any(not isinstance(k, int) or not 0 <= k < 3 for k in contexts):
        raise ValueError("expected at most 16 valid contexts")
    if len(model) != 3 or any(not isinstance(n, int) or not 0 < n < 16 for n in model):
        raise ValueError("model must specify three nonzero binary laws in sixteenths")
    return tuple(model[k] for k in contexts)


def interval(probs, bits):
    d = 1 << (4 * len(probs))
    lo, hi = 0, d
    for p, bit in zip(probs, bits):
        mid = lo + (hi - lo) * p // 16
        if bit:
            lo = mid
        else:
            hi = mid
    return lo, hi, d


def encode(contexts, bits, model):
    probs = probabilities(contexts, model)
    if len(probs) != len(bits) or any(not isinstance(b, int) or b not in (0, 1) for b in bits):
        raise ValueError("expected one binary label per context")
    lo, hi, d = interval(probs, bits)
    for width in range(4 * len(probs) + 1):
        step = d >> width
        code = (lo + step - 1) // step
        if (code + 1) * step <= hi:
            return code, width
    raise AssertionError("interval endpoints are on the full dyadic grid")


def decode(contexts, payload, model):
    probs = probabilities(contexts, model)
    code, width = payload
    if not 0 <= width <= 4 * len(probs) or not 0 <= code < (1 << width):
        raise ValueError("invalid payload")
    d = 1 << (4 * len(probs))
    step = d >> width
    point = code * step
    lo, hi, bits = 0, d, []
    for p in probs:
        mid = lo + (hi - lo) * p // 16
        bit = int(point >= mid)
        bits.append(bit)
        if bit:
            lo = mid
        else:
            hi = mid
    if point + step > hi:
        raise ValueError("payload interval crosses a message boundary")
    return tuple(bits)


def report(label, contexts, bits, model):
    code, width = encode(contexts, bits, model)
    assert decode(contexts, (code, width), model) == bits
    probs = probabilities(contexts, model)
    lo, hi, d = interval(probs, bits)
    ideal = -log2((hi - lo) / d)
    edges = [(p, b) for k, p, b in zip(contexts, probs, bits) if k != 0]
    correct = sum((p < 8) == b for p, b in edges)
    print(f"{label} ideal={ideal:.6f} payload={width} ({code:0{width}b}) edges={correct}/{len(edges)}")


if __name__ == "__main__":
    for label, context, bits in (
        ("base", CONTEXTS, BITS),
        ("reweighted", CONTEXTS[1:] + (2,), BITS[1:] + (1,)),
    ):
        for name, model in MODELS.items():
            report(f"{label} {name}", context, bits, model)
