struct P { n: i64, tag: String }
fn chk(n: i64) -> Result<i64, String> { if n < 0 { Err("neg".to_string()) } else { Ok(n) } }
fn wrapped(n: i64) -> Result<i64, String> { let v = chk(n).map_err(|e| format!("wrapped {e}"))?; Ok(v + 1) }
fn need(v: &[i64]) -> Result<i64, String> { let f = v.first().copied().ok_or("empty")?; Ok(f) }
fn main() {
    let a = chk(-1).unwrap_or(9);
    let b = chk(-1).unwrap_or_else(|e| e.len() as i64);
    let c = chk(5).ok();
    println!("{a} {b} {}", c.unwrap_or(0));
    for n in [2, -2] { match wrapped(n) { Ok(v) => println!("{v}"), Err(e) => println!("{e}") } }
    match need(&[]) { Ok(v) => println!("{v}"), Err(e) => println!("{e}") }
    let mut ps = vec![P { n: 2, tag: "b".into() }, P { n: 1, tag: "a".into() }, P { n: 2, tag: "c".into() }];
    ps.sort_by_key(|p| p.n);
    for p in &ps { print!("{}{} ", p.tag, p.n); }
    println!();
    let mx = ps.iter().max_by_key(|p| p.n);
    if let Some(p) = mx { println!("max {}", p.tag); }
    ps.retain(|p| p.n > 1);
    let w = vec![1, 2, 3, 4];
    let f: Vec<i64> = w.iter().filter_map(|x| if *x % 2 == 0 { Some(x * 10) } else { None }).collect();
    println!("{} {} {} {}", ps.len(), f.len(), f.iter().sum::<i64>(), (-7i64).rem_euclid(3));
    for (x, y) in w.iter().zip(f.iter()) { println!("{x}-{y}"); }
    let mut i = 0;
    while i < 10 { i += 3; if i == 6 { continue; } println!("{}", i / 2); }
}
