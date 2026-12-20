"""Check a small binary code's weight identity by enumerating its dual."""
from math import comb

def histogram(words):
    counts = [0]*5
    for w in words:
        counts[w.bit_count()] += 1
    return counts

def choose(n,k):
    return comb(n,k) if 0 <= k <= n else 0

def dual_counts(counts):
    return [sum(c * sum((-1)**j * choose(i,j)*choose(4-i,k-j)
                        for j in range(k+1)) for i,c in enumerate(counts))
            for k in range(5)]

if __name__ == "__main__":
    cases = 0
    for a in range(1,16):
        for b in range(a+1,16):
            counts = histogram([0,a,b,a^b])
            reference = histogram(x for x in range(16)
                                  if (x&a).bit_count()%2 == (x&b).bit_count()%2 == 0)
            assert dual_counts(counts) == [4*v for v in reference]
            cases += 1
    assert histogram([0,3,12,15]) == [1,0,2,0,1]
    print(f"weights fixtures={cases} example=1,0,2,0,1")
