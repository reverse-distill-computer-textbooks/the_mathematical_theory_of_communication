# Shannon’s seven proof supplements

This guide groups the appendices after §29 of the 1949 Shannon–Weaver volume. The [corrected transcription of the two-part 1948 article](https://people.math.harvard.edu/~ctm/home/text/others/shannon/entropy/entropy.pdf) is a comparison source, not the source of the book’s pagination or placement. Headings and examples below are editorial.

## Appendix 1 · Count allowed blocks on a state graph

A finite-state constraint tells you which next symbols are legal after each history type. Count paths of length L with a state-indexed recurrence instead of enumerating every binary word. For example, allow a 1 only after at least two 0s since the preceding 1. From the earliest repetition-eligible state, a block begins either with 0, which leaves the same eligibility, or with 100 if it begins with 1 and has at least three positions available. Consequently the count for lengths L≥3 satisfies a_L=a_{L−1}+a_{L−3}. Boundary cases need separate counts. An exponential ansatz gives growth factor ρ with ρ³=ρ²+1, and log₂ρ measures asymptotic bits per symbol position for this noiseless constraint.

## Appendix 2 · Derive entropy from consistent regrouping

The grouping rule makes a coarse choice followed by a conditional refinement agree with directly reporting a fine choice. If A(n) is the entropy of n equally likely outcomes, grouping a uniform selection from mn outcomes into m equal groups gives A(mn)=A(m)+A(n). Monotone growth and this relationship force the logarithmic form up to a constant. As a finite check, first choose which of groups of sizes one and three holds a uniformly selected item among four. Then H(1/4,3/4)+(3/4)log₂3=2 bits. The factor 3/4 matters because no second-stage uncertainty remains in the singleton group. Without that factor the calculation double counts the refinement.

## Appendix 3 · Connect ergodic source behavior with typical blocks

For long blocks of an ergodic source under suitable conditions, the normalized log probability fluctuates less around the entropy rate. In an independent Bernoulli source with probability 1/4 of a one, an observed block with frequency q of ones has per-symbol surprise −q log₂(1/4)−(1−q)log₂(3/4). As q approaches 1/4 this approaches the entropy of the source. This explains why a high-probability set can be much smaller than all binary strings. Stationarity alone is not enough for one common long-run rate: a mixture that picks one of two biased sources once and keeps it forever retains a latent choice affecting long-run observations.

## Appendix 4 · Choose transition probabilities that attain the constrained rate

Counting permitted paths gives an upper bound; choosing a distribution that attains the same entropy rate is a separate step. With unit-length edges and a positive eigenvector v of the adjacency matrix at eigenvalue ρ, assign probability v_j/(ρv_i) to an edge i→j. Outgoing probabilities sum to one by the eigenvector equation. For a length-L path, intermediate v factors cancel, leaving v_last/(ρ^L v_first); therefore surprise per step tends to log₂ρ when the state set is finite. For adjacency rows (1,1) and (1,0), ρ satisfies ρ²=ρ+1 and v=(ρ,1). The second state returns to the first with probability one, not one half.

## Appendix 5 · Pass stationarity and ergodicity through a time-compatible map

A measurable transformation that commutes with time shifts turns a stationary input process into a stationary output, because the probability of an output event is the probability of its preimage, and shifting commutes with taking the corresponding event. Ergodicity also passes to the output: the preimage of an invariant event is invariant, so its probability is zero or one under an ergodic input. For two-sided IID bits, the output Y_t=X_t XOR X_{t−1} is produced by the same rule at each time and inherits the two properties. A transformation that overwrites time zero with a special symbol does not commute with shifts, so the argument would not justify stationarity.

## Appendix 6 · Bound the entropy power of a sum

Entropy power is the variance a Gaussian would need to have the same differential entropy (in the scalar case). Distinguish it from actual variance. For independent Gaussian noises of variances 2 and 5, the sum is Gaussian of variance 7, and its entropy power is exactly 7. For general independent noises under the usual regularity assumptions, the entropy-power inequality gives entropy power of the sum at least the sum of the input entropy powers. The Gaussian maximum-entropy bound places it at most the sum of the actual variances. Those bounds agree in the scalar Gaussian example, not for arbitrary noises. This is why replacing all entropy powers by measured variances can hide a real gap.

## Appendix 7 · Define shared information through finite partitions

A joint measure for input/output signals can be summarized by finite partitions: replace each signal by its cell label, then compute ordinary mutual information of the pair of labels. This avoids requiring a density on the original signal space. As a finite check, let X choose one of four equally likely labels and let Y report only whether it is among the first two. Then Y is a balanced deterministic bit and I(X;Y)=1 bit. Coarsening X to a single cell loses all of that information. Comparing refinements reveals which observations preserve dependence; a chosen partition is a lower-bound probe rather than an assurance that it captures everything in the signal pair.
