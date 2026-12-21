fn main() {
    let mut s = 0;
    for i in 1..=10 {
        if i % 2 == 0 { s += i; } else { s -= 1; }
    }
    println!("s={}", s);
    let mut n = 5;
    while n > 0 { n -= 2; }
    println!("n={}", n);
}
