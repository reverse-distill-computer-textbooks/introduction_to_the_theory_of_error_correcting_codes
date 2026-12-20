fn syndrome(w: u32) -> u32 {
    (1..=7).filter(|i| w >> (i-1) & 1 != 0).fold(0, |s,i| s ^ i)
}
fn encode(m: u32) -> u32 {
    let w = [2,4,5,6].into_iter().enumerate().map(|(j,i)| (m >> j & 1) << i).sum();
    let s = syndrome(w);
    w | (s & 1) | (s & 2) | ((s & 4) << 1)
}
fn correct(w: u32) -> u32 {
    let s = syndrome(w);
    if s == 0 { w } else { w ^ (1 << (s-1)) }
}
fn main() {
    let words: Vec<_> = (0..16).map(encode).collect();
    for &w in &words {
        for e in std::iter::once(0).chain((0..7).map(|i| 1 << i)) {
            let x = w ^ e;
            let nearest: Vec<_> = words.iter().copied().filter(|y| (x ^ y).count_ones() <= 1).collect();
            assert_eq!(nearest, [w]);
            assert_eq!(correct(x), w);
        }
    }
    println!("hamming fixtures=128 example={:07b}", encode(5));
}
