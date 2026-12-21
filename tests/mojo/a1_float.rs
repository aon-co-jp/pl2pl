fn avg(a: f64, b: f64) -> f64 {
    (a + b) / 2.0
}
fn main() {
    let x = avg(3.0, 4.5);
    println!("{:.2}", x);
    println!("{}", x > 3.0);
}
