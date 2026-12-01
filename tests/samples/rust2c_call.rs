fn show(n: i32) {
    println!("n={}", n);
}
fn sq(n: i32) -> i32 {
    let m = n * n;
    return m + 1;
}
fn main() {
    let a = sq(3);
    show(a);
}
