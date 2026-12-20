# Appendix companion: interpreting code data

[Wiley's edition page](https://onlinelibrary.wiley.com/doi/book/10.1002/9781118032749) identifies the Appendix as pages 189–198. The accessible catalog does not identify numbered subdivisions. The following is an original study aid, not a transcription of that appendix or a reproduction of its tables.

## Record the conventions before comparing parameters

Write down the field size, the block length, and whether a reported size is dimension or number of words. For a $q$-ary linear code of dimension $k$, the size is $q^k$; square brackets often identify linear-code parameters. For a nonlinear code a listed size need not be a field power.

## Check quantities that are easy to recompute

A small generator matrix can be checked by enumerating its linear combinations, counting words by weight, and testing row independence. Verify a proposed check matrix by testing generator rows against check rows and checking that the ranks have the required sum. These are finite consistency checks, not a proof of optimality among all codes.

## Worked example

The binary generator rows $1100$ and $0011$ have span $\{0000,1100,0011,1111\}$. There are four words, dimension two, and minimum distance two. Confirm that the same two rows are a full-rank parity check: their dot products vanish modulo two and the two ranks sum to four.

## Self-check

**A code has minimum distance two. Does it correct every single-bit error?** No. A received word can be halfway between two valid words. It does detect every single-bit error under the model that the sent word is valid.
