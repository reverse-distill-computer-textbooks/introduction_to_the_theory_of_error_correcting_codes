# Error-control self-checks

## Do not substitute detection for correction

**Question.** A binary code has distance four. Can it detect three errors? Can it correct two unknown errors?

**Answer.** A pure membership check detects every nonzero error pattern of weight at most three, because no distinct valid word is that close. A nearest-word decoder guarantees correction only through distance one. An explicitly designed decoder can reject some or all errors outside its correction policy, but success is not implied by the distance statement alone.

## Describe the change to the code

**Question.** Removing a coordinate from every codeword and first restricting that coordinate to zero before removing it sound similar. Why does the order matter?

**Answer.** The first maps the whole original code; the second maps a proper subcode unless the coordinate was already identically zero. Counts, dimension and minimum distance can differ. For a small code, count images and compare minimum nonzero weights instead of guessing from length.

## Measure what a statistic forgets

**Question.** Two linear codes have identical weight distributions. Does that show they are equivalent by a coordinate permutation?

**Answer.** No. The histogram counts weights and forgets which coordinates appear together in supports. Use it to reject equivalence when the histograms differ; use stronger structural invariants or an explicit equivalence when they match.
