fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn half(x: f64) -> f64 {
    return x / 2.0;
}

fn main() {
    let s = add(3, 4);
    let h = half(5.0);
    println!("s={} h={:.2}", s, h);
}
