fn show(n: i32) {
    if n > 5 {
        return;
    }
    println!("n={}", n);
}
fn main() {
    show(3);
    show(9);
}
