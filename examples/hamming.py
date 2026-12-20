"""Hamming (7,4) for single random storage-bit errors."""
def syndrome(w):
    s = 0
    for i in range(1, 8):
        if w >> (i - 1) & 1:
            s ^= i
    return s

def encode(m):
    w = sum((m >> j & 1) << i for j, i in enumerate((2,4,5,6)))
    s = syndrome(w)
    return w | (s & 1) | ((s & 2)) | ((s & 4) << 1)

def correct(w):
    s = syndrome(w)
    return w ^ (1 << (s-1)) if s else w

if __name__ == "__main__":
    words = [encode(m) for m in range(16)]
    assert len(set(words)) == 16
    for w in words:
        for e in [0] + [1 << i for i in range(7)]:
            x = w ^ e
            assert [y for y in words if (x ^ y).bit_count() <= 1] == [correct(x)] == [w]
    print(f"hamming fixtures=128 example={encode(5):07b}")
