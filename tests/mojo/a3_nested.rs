fn is_prime(n: i64) -> bool {
    if n < 2 { return false; }
    let mut i = 2;
    while i * i <= n {
        if n % i == 0 { return false; }
        i += 1;
    }
    true
}
fn main() {
    let mut c = 0;
    for n in 2..50 {
        if is_prime(n) { c += 1; }
    }
    println!("primes={}", c);
}
