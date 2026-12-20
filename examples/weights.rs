fn histogram(words: impl IntoIterator<Item=u32>) -> [i32;5] {
    let mut c = [0;5];
    for w in words { c[w.count_ones() as usize] += 1; }
    c
}
fn choose(n: usize,k: usize) -> i32 {
    const C: [[i32;5];5] = [[1,0,0,0,0],[1,1,0,0,0],[1,2,1,0,0],
                           [1,3,3,1,0],[1,4,6,4,1]];
    C[n][k]
}
fn main() {
    let mut cases = 0;
    for a in 1..16 {
        for b in a+1..16 {
            let c = histogram([0,a,b,a^b]);
            let want = histogram((0u32..16).filter(|x| (x&a).count_ones()%2 == 0 && (x&b).count_ones()%2 == 0));
            for (k, expected) in want.into_iter().enumerate() {
                let got: i32 = c.iter().enumerate().map(|(i,&v)| {
                    v*(0..=k).map(|j| (if j%2==0 {1} else {-1})*choose(i,j)*choose(4-i,k-j)).sum::<i32>()
                }).sum();
                assert_eq!(got,4*expected);
            }
            cases += 1;
        }
    }
    assert_eq!(histogram([0,3,12,15]),[1,0,2,0,1]);
    println!("weights fixtures={cases} example=1,0,2,0,1");
}
