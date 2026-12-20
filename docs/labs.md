# Error-control labs

These toy models study accidental storage errors and finite classroom codes. Run the commands from the repository root.

## Single-bit correction

[Python](../examples/hamming.py) and [Rust](../examples/hamming.rs)

Place parity at positions 1, 2, and 4, with data at 3, 5, 6, and 7. The XOR of the indices of the set bits is zero on valid words. Flipping one bit changes that XOR to the flipped position. The independent decoder scans every codeword by Hamming distance. All 16 inputs and eight allowed noise cases give 128 fixtures. This decoder does not reliably detect two-bit errors.

## Compare primal and dual weights

[Python](../examples/weights.py) and [Rust](../examples/weights.rs)

For all 105 unordered pairs of distinct nonzero four-bit generators, form the four codewords and count their weights. Enumerate the dual by two direct dot-product tests. Verify the MacWilliams relation by extracting powers from the product $(1+z)^{4-i}(1-z)^i$ for each weight $i$. Compare integer coefficients before dividing by four. The generators 0011 and 1100 give weights counted as 1, 0, 2, 0, 1. This exhaustive verification concerns only the tiny fixture space.

## Run and verify
```sh
for lab in hamming weights; do
  python3 examples/"$lab".py > "/tmp/$lab.python"
  rustc --edition=2021 -D warnings examples/"$lab".rs -o "/tmp/$lab"
  "/tmp/$lab" > "/tmp/$lab.rust"
  diff "/tmp/$lab.python" "/tmp/$lab.rust"
  cat "/tmp/$lab.rust"
done
```
