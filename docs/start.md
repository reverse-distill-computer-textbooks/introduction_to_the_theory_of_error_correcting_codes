# Read a code from both ends

These notes accompany the third edition of Vera Pless's text. The [chapter index](../CHAPTERS.md) follows the numbering in the [edition record](references.md). Separate encoding, noise, and correction: each has a different contract.

![Data encodes to a valid codeword, a noisy channel may alter a coordinate, and the receiver checks its assumptions](../figures/noise.svg)

## Start with the guarantee

A minimum distance of three guarantees correction of one unknown bit error. It does not guarantee that the same one-error decoder will flag every two-bit error: a received word may lie within distance one of the wrong codeword. Ask whether the receiver knows where the error occurred (an erasure), whether it must detect or correct, and which error patterns are in scope.

## Pick an independent check

For a small code, enumerate not only codewords but noisy received words. Compare a decoder that uses parity equations with a direct distance calculation. A second useful check is to enumerate the orthogonal code directly and compare its weight histogram with the transform of the original histogram. The [Python/Rust labs](labs.md) reproduce both checks on deliberately tiny instances.

## Read by topic

Begin with [distance](01.md), then [linear code tools](02.md), [one field-based example](03.md), and [finite fields](04.md). Continue through [cyclic structures](05.md), [symmetries](06.md), [BCH and Reed–Solomon ideas](07.md), [weight distributions](08.md), [designs](09.md), and [uniqueness](10.md). Finish with the [review](review.md) and the [appendix companion](app-a.md).
