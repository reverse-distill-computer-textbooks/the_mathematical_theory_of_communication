# The Mathematical Theory of Communication

The 1949 volume prints Warren Weaver’s broad introduction first and Claude Shannon’s mathematical paper second. Weaver distinguishes accurate symbol delivery, meaning, and effect. Shannon defines and solves the technical problem under specific source, channel, and fidelity models.

![Three layers of communication: delivery, interpretation, and action.](assets/levels.svg)

## Reading route

1. Start with [Weaver’s essay](chapters/weaver.md) and [Shannon’s introduction](chapters/shannon-intro.md). Pick a system you know and separate the symbol error rate from what a receiver actually decides.
2. Read Parts I–II together. Source coding uses predictability to shorten descriptions; channel coding gives signals enough structure to survive noise. Run [the model-comparison lab](chapters/lab-interval-code.md) from the entropy and source coding chapters, then [the repetition lab](chapters/lab-repetition.md) after the noisy-channel theorem.
3. Read Parts III–V with a units ledger. Is the rate per sample, per channel use, or per second? Distinguish differential entropy from a count of bits, and state the loss criterion before discussing fidelity. The [appendices](chapters/shannon-appendices.md) explain seven supporting proof ideas.

## Three checks for any example

- **What is random?** Identify the message, noise, and any state transitions separately.
- **What is constrained?** State the shared coding context, power, bandwidth, block length, and reconstruction quality where applicable.
- **What is scored?** Exact recovery, average distortion, code length, and task success are different measurements.

[Edition sources and run instructions](README.md)
