# Warren Weaver · Communication at three levels

Original companion to the first essay in the 1949 Illinois Press volume. Section identifiers follow the [printed essay](https://raley.english.ucsb.edu/wp-content/Engl800/Shannon-Weaver.pdf), cross-checked against the [1949 volume transcript](https://studylib.net/doc/27005391/shannon-weaver-1949-mathematical).

## 1 Separate three questions about communication

### 1.1 Decide what counts as a message

Communication can be modeled as one system selecting something that another system receives or acts on, whether the representation is text, images, or control signals. The modeling boundary is yours to specify. In a library kiosk, the message could be a printer-status code, a visual icon formed from it, or the instruction a patron takes from that icon. An engineer who needs to verify the kiosk's connection should begin with the code; a designer measuring whether patrons understand it needs the icon and an interpretation task. **Check:** Can two different icons count as the same message? Yes, if the protocol defines them as the same status and the question concerns only that status. For an accessibility study, preserving their visual and audible distinctions may be essential.

### 1.2 Measure fidelity, interpretation, and effect separately

Weaver distinguishes technical delivery (A), communication of intended meaning (B), and desired effects on conduct (C). Consider a notice saying “collection closes at six.” If the last character is corrupted, that is a technical issue. If the text arrives exactly but recipients disagree about whether it means 6 a.m. or 6 p.m., examine semantics. If recipients understand 6 p.m. but cannot arrive on time, investigate action and context. Design one assessment per level: compare sent and received symbols, test interpretation in a specified audience, and measure the desired outcome with appropriate controls. **Check:** Does making a sentence unambiguous guarantee compliance? No. Correct interpretation is not evidence of sufficient time, incentives, or ability to act.

### 1.3 Treat the levels as connected without making them equivalent

A technical failure can create a problem at another level, but fixing the first does not automatically fix the others. A quiet community-center loudspeaker may let listeners miss the word “not.” Improving transmission might resolve that failure without changing the wording. But if the perfectly audible phrase “usual entrance” points different people to different doors, a better loudspeaker does not settle interpretation. And if the right door is hard to reach, both technical and semantic checks may pass while the desired result still fails. Use this layered diagnosis before selecting an intervention. **Check:** Should one track only how many people enter the right door? No; that outcome alone cannot distinguish hearing, interpretation, and physical access problems.

## 2 Make technical communication measurable

### 2.1 Draw the system boundary before computing reliability

Separate source, transmitter, channel, receiver, and destination. A room scheduler picks a room identifier; a transmitter encodes it into a signal; the channel changes that signal according to a model; a receiver decodes it; a display presents it. If the channel can flip bits, a checksum may flag a technical mismatch. It cannot check that the scheduler selected an appropriate room before encoding. Use a boundary diagram to decide where to inject tests and what constitutes a failure. **Worked case:** When the scheduler emits room 12 and the remote display also says 12 despite room 12 being unavailable, the modeled transmission succeeded. To catch the actual error, compare scheduling decisions with resource availability, rather than changing the transmission code.

### 2.2 Measure uncertainty over possible messages

Information theory assigns quantities using the probabilities of possible outcomes, not a judgement of the value of the statement. For a two-status kiosk emitting “ready” with probability 3/4 and “wait” with probability 1/4, their surprisals are about 0.415 and 2 bits respectively. The average entropy is about 0.811 bits per independent status. This is useful for comparing source models or constructing compression schemes: a skewed distribution permits uneven descriptions. It does not say “wait” is twice as valuable or certify that any patron understands it. **Check:** What happens to entropy if statuses alternate deterministically after a known initial state? Their per-position conditional uncertainty is zero, though pooled symbol frequencies are balanced. Use the relevant sequence model.

### 2.3 Measure capacity under explicit channel constraints

Capacity concerns the greatest information rate supportable with arbitrarily small error under a specified channel model and resources. It is not equal to the literal rate at which symbols can be sent. On an ideal binary erasure channel with independent erasure probability 0.25 and erasures marked at the receiver, each successful delivery can reveal at most one bit and uniform input achieves one bit on those deliveries. Capacity is therefore 0.75 bits per use. A goal of 0.6 information bits per use is below that limit; a particular short code may still miss a strict error budget. **Check:** Why does treating an erasure as an undetected flip change the problem? The receiver then lacks the knowledge that tells which positions are uninformative.

### 2.4 Use coding to meet a rate and an error budget

Source coding takes advantage of predictability; channel coding adds structure to distinguish possible transmissions after disturbance. These are compatible operations with different purposes. Consider a status stream where “idle” is common. A short codeword can reduce average length, but one flipped code bit can break synchronization if framing is absent. A separately framed block code can introduce redundancy to make transmission failures detectable or correctable. Evaluate compression, correction, latency, and decoder cost rather than declaring that redundancy is always wasteful. **Worked check:** Sending one bit as 000 or 111 corrects one bit flip under nearest-neighbor decoding, but uses three channel symbols for that bit. Whether that is a good exchange depends on the failure model and timing budget.

### 2.5 Distinguish random disorder from useful evidence

Noise can increase uncertainty in a received signal without helping the receiver infer the transmitted message. If a channel flips a fair input bit with independent probability 1/2, the output is still a fair bit, but its distribution is identical for either input. It has entropy one bit and conveys zero mutual information about the input. Use mutual information or a directly specified error criterion rather than raw output entropy to evaluate reliability. Dependence between disturbances matters too. **Check:** Sending three copies helped for independent rare flips, but what if one shared disturbance flips all copies together? A majority decoder would be wrong whenever that disturbance occurs. Redundancy only helps if the structure of likely errors leaves something informative for decoding.

### 2.6 State what fidelity means for continuous signals

A continuous waveform model needs assumptions about bandwidth, noise, and usable power, not just a count of decimal places in the receiver. Under a flat additive white Gaussian noise model with bandwidth B and usable in-band signal-to-noise power ratio S/N, C=B log₂(1+S/N). For B=2 kHz and S/N=3, this gives 4 kb/s under those assumptions. Which reconstruction is acceptable is a separate question; mean squared error may be suitable for a numeric trace but miss short peaks that are important to the application. **Check:** Does adding bandwidth necessarily double this capacity with fixed total power and white noise spectral density? No. In-band noise then changes with bandwidth, so the S/N term is not fixed.

## 3 Relate technical results to meaning and action

### 3.1 Use the layers to design an evaluation

A mathematical treatment at A can provide useful prerequisites for B and C, and can suggest how to formalize them. It does not identify what a message means or how to judge its success without further assumptions. Imagine sending an accurate map to volunteers. Test byte recovery for A, destination identification for B, and timely arrival for C. If volunteers identify the destination and still arrive late, measure traversable routes and travel time rather than increasing the radio rate. Conversely, a perfectly understood fallback convention might let volunteers arrive despite some packet losses. **Check:** Can good outcomes establish technical fidelity? No. Prior knowledge can cause the intended action even when the communicated signal is faulty.

### 3.2 Transfer the model only after supplying a new contract

The engineering model is general because it applies across many signaling media. To extend its reasoning to interpretation or effectiveness, explicitly define the relevant transformations, audience, and loss. A display's “hold” and “pause” may be equivalent for one operator and different for another; no lossless bit codec answers that question. An application may tolerate harmless reformulation but heavily penalize an erroneous decision. The [compression versus decisions](lab-interval-code.md) lab separates accurate coding from the choice of outcome to optimize. **Check:** Suppose two decoders produce the same technical error rate but one disproportionately confuses two critical statuses. Are they equivalent for the application? Not if the application assigns those confusions greater loss. Specify the cost matrix and reassess.
