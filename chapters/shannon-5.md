# Shannon Part V · How much information fidelity requires

These notes follow §§27–29 of Shannon’s contribution to the 1949 Illinois Press volume, before the original article’s acknowledgments and appendices. The examples use modern notation for distortion and rates.

## 27 Make reconstruction error measurable

A fidelity criterion assigns a cost to replacing a source value x with an approximation y. Mean-square error emphasizes large deviations; absolute error treats the same doubled error as twice rather than four times as costly. Suppose a two-sample reconstruction R₁ makes errors (0,4) and another R₂ makes errors (2.5,2.5). Their mean absolute errors are 2 and 2.5, favoring R₁; mean-square errors are 8 and 6.25, favoring R₂. Neither verdict is universally right: choose the criterion to fit which errors matter in the downstream use. Also distinguish a bound on *mean* distortion from an explicit limit on every reconstruction. **Check:** Does mean-square error at most 1 forbid every point error from exceeding 1? No. For instance, a two-unit error in one of eight positions contributes only 4/8 to the mean.

## 28 Minimize the information needed for a distortion target

For a memoryless source and a per-symbol cost d, write R(D)=inf I(X;Y) over conditional laws for the reconstruction Y subject to E[d(X,Y)]≤D. The source law is fixed; the reconstruction rule is the design choice. For a fair bit with Hamming distortion, choose Y=X⊕E with an independent flip E of probability D. The output is fair and H(X|Y)=h₂(D), so the resulting mutual information is 1−h₂(D). To see optimality for 0≤D≤½, observe that given Y and the mismatch bit one can reconstruct X. Thus H(X|Y)≤H(X⊕Y)≤h₂(D). At D=0.1 the rate is about 0.531 bits per source symbol. **Check:** Can a constant reconstruction reach distortion 1/2? Yes for the fair bit, while sending no information. This covers a boundary the positive-rate formula meets at D=1/2.

## 29 Calculate a rate for Gaussian distortion by matching a bound

For an independent Gaussian source with variance σ² and squared-error distortion D, R(D)=½ log₂(σ²/D) bits per sample when 0<D<σ². A lower bound follows because H in the continuous calculation is differential entropy: h(X|Y)=h(X−Y|Y)≤h(X−Y), and among errors of a given second moment the centered Gaussian maximizes entropy. For achievability, model X as Y+E with independent Gaussian E of variance D and Y of variance σ²−D. This keeps the required law of X and attains equality in the bound; it does not require the encoder to know a physical noise sample. With σ²=16 and D=1, the result is 2 bits per sample. **Check:** What happens at D=16? A constant reconstruction at the source mean attains the distortion with zero rate, so the logarithmic formula should not be extrapolated to a negative rate for larger D.

## Acknowledgments and intellectual context

The original volume closes Shannon’s main text by crediting Bell Labs colleagues for criticism and suggestions, and Norbert Wiener for work on filtering and predicting stationary ensembles. The connection is clearest when distinguishing a predictor that infers a signal from a communication channel that carries a selected message. Both can use a stationary stochastic model, but they do not optimize the same objective.
