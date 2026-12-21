fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { return a; }
    gcd(b, a % b)
}
fn fact(n: i64) -> i64 {
    if n <= 1 { return 1; }
    n * fact(n - 1)
}
fn main() {
    println!("gcd={} fact={}", gcd(48, 18), fact(10));
}
