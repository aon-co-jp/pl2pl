enum Shape { Circle(f64), Rect { w: i64, h: i64 }, Empty }
fn describe(s: &Shape) -> String {
    match s {
        Shape::Circle(r) if *r > 1.0 => format!("big circle {r}"),
        Shape::Circle(r) => format!("circle {}", r),
        Shape::Rect { w, h } => format!("rect {}", w * h),
        Shape::Empty => "empty".to_string(),
    }
}
fn parse(n: i64) -> Result<i64, String> { if n < 0 { return Err(format!("neg {n}")); } Ok(n * 2) }
fn run(n: i64) -> Result<i64, String> { let a = parse(n)?; Ok(a + 1) }
fn find(v: &[i64], x: i64) -> Option<usize> { v.iter().position(|y| *y == x) }
fn main() {
    let shapes = [Shape::Circle(2.0), Shape::Circle(0.5), Shape::Rect { w: 3, h: 4 }, Shape::Empty];
    for s in shapes.iter() { println!("{}", describe(s)); }
    for n in [3, -1] {
        match run(n) { Ok(v) => println!("ok {v}"), Err(e) => println!("err {e}") }
    }
    let v = vec![5, 6, 7];
    if let Some(i) = find(&v, 6) { println!("at {i}"); } else { println!("no"); }
    let Some(x) = find(&v, 7) else { return; };
    let mut k = 0;
    let got = loop { k += 1; if k * k > 20 { break k; } };
    let label = if x > 1 { "hi" } else { "lo" };
    println!("{got} {label} {:>4}|{:<4}|{:04}", 7, "ab", 5);
    let s = String::from("héllo world");
    println!("{} {} {}", s.len(), s.to_uppercase(), s.split_whitespace().count());
}
