fn main() {
    let mut v = [0i64; 8];
    for i in 0..8 { v[i] = (i * i) as i64; }
    let mut t = 0;
    for i in 0..8 { t += v[i]; }
    println!("t={} last={}", t, v[7]);
}
