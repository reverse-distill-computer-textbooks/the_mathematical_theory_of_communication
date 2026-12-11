# Shannon Part II · Discrete communication with noise

The numbered sections below are from Shannon's contribution, not Weaver's introductory essay. Use base-two logarithms and distinguish rates per channel use from rates per second.

## 11 Describe the noise as a conditional law

A channel tells you the distribution of the receiver's observation given the transmitted symbols. A deterministic relabeling need not lose information: if a four-symbol interface rotates every label by one modulo four, the receiver can reverse the permutation. A noisy channel may instead give several possible observations for the same transmission. If one of four equiprobable labels is replaced by an explicit erasure with probability 0.2, then on an ordinary output uncertainty about the input is zero; on an erasure it is two bits. Average conditional uncertainty is therefore 0.4 bit per use. **When:** Begin with such a model when deciding which observations are available and whether ambiguity is reversible. If erasures come in runs, a memoryless matrix fitted from isolated uses is not sufficient to predict block errors.

## 12 Measure what the receiver still does not know

Equivocation is the conditional uncertainty about input after observing output, H(X|Y). It differs from H(Y|X), which describes how uncertain the output remains given the input. These determine the same mutual information from opposite directions: I=H(X)−H(X|Y)=H(Y)−H(Y|X). For a binary input choosing one with probability 1/4 and an independent visible erasure probability 1/5, I=(4/5)h₂(1/4)≈0.649 bit per use. Because a visible erasure supplies no input evidence and an ordinary output supplies complete evidence, this computation works for any bias. **Check:** Is 0.649 the channel capacity? No. In this model a uniform input maximizes the input entropy at one bit and achieves 0.8 bit per use. Use capacity to compare feasible signaling schemes, not to describe every source-driven operating point.

## 13 Separate reliable coding from the impossibility bound

For a memoryless discrete channel the sharp threshold is an achievable rate limit, not an assertion about a particular encoder. Randomly select long codewords under a favorable input law. The true word and the observation usually agree with their intended joint statistics; an unrelated candidate rarely exhibits the necessary correlation. The chance that any rival appears plausible grows with the number of rivals, so the margin between rate and mutual information matters. Conversely the channel can convey at most its capacity times its number of uses, leaving residual uncertainty above that budget. **Check:** To send 120 equiprobable message bits over 200 uses of a channel of capacity 0.5, at least 20 bits of conditional entropy remain. This does not mean exactly 20 positions are incorrect: conditional entropy measures uncertainty over the whole message.

## 14 Match engineered redundancy to the actual disturbance

Redundancy helps only when noise is unlikely to move the transmitted word toward another plausible message. Triple repetition with majority decoding under independent crossover probability 0.1 has message error 3(0.1)²(0.9)+(0.1)³=0.028, better than uncoded 0.1, but it consumes three uses per message bit. If the same random flip affects all three copies, majority has error 0.1; the redundancy was placed where all copies share the same failure. **When:** Test candidate code behavior under representative correlation and compare equal payload rate and latency budgets. Existence proofs may rely on unwieldy codebooks and searches, so feasibility under capacity is not evidence of an efficient decoder. Likewise source redundancy can assist inference if it is left visible to the receiver, but should not count as independent protective evidence without a model.

## 15 Optimize a small asymmetric example

Consider binary input X where zero always gives output zero, while one gives one with probability 1/2 and zero otherwise. If q=Pr(X=1), then output one occurs with probability q/2, so I(q)=h₂(q/2)−q. Differentiating gives ½log₂((2−q)/q)−1; it vanishes at q=0.4. Since I is concave, that law achieves capacity h₂(0.2)−0.4≈0.322 bit per use. Using equally likely inputs yields h₂(0.25)−0.5≈0.311, not the maximum. **Why and when:** Work the optimization explicitly when some inputs are noisier or more distinctive than others. A row's entropy alone does not decide whether it should be used frequently: changing its probability also changes the entire output distribution against which its information is measured.

## 16 Look for structure that simplifies the maximum

If every channel row has the same entropy and some input law makes the output uniform, then capacity is log₂ of the output alphabet size minus the common row entropy. The proof is that conditional entropy is fixed and uniform output attains the largest possible output entropy. For a four-symbol cyclic channel that either preserves the input with probability 3/4 or increments it by one modulo four with probability 1/4, the uniform law gives capacity 2−h₂(1/4)≈1.189 bits per use. In another useful special case, inputs split into groups whose outputs never overlap: the output reveals the group, so optimize H(group)+the probability-weighted conditional capacities. **Check:** If those capacities are 0 and 2, their group weights are 1:4 and overall capacity is log₂5, not the average of the group capacities.

## 17 Match a code to a precisely bounded noise model

Take binary blocks of length four where the noise independently chooses either the mask 0000 or 1100 with equal probability. Each codeword has two possible received strings, and these form disjoint pairs under XOR by 1100. Choose one representative from each pair by holding the first transmitted coordinate at zero and using the other three for payload. The received first coordinate says which mask occurred, so the decoder can undo the disturbance. The channel conveys three bits per block with zero error on this model. Capacity is also three: H(Y|X)=1 bit and H(Y)≤4, with uniform input giving equality in the output bound. **When:** A perfectly matched finite code is possible for some constrained noise laws. Test the assumption directly; if another mask can occur, this decoder is no longer guaranteed correct.

**Reading alignment:** Part II contains §§11–17 in the [1949 book text](https://studylib.net/doc/27005391/shannon-weaver-1949-mathematical) and the [MIT-hosted corrected 1948 paper](https://web.mit.edu/6.441/spring05/reading/shannon1948.pdf). The 1948 installment places appendices after §17 before Part III; the 1949 book moves into the continuous treatment before §18. The headings, examples, and checks above are original.

Compare the asymptotic capacity argument with [the finite repetition lab](lab-repetition.md).
