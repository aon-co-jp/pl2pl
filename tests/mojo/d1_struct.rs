struct P { x: i64, y: i64 }
fn add(a: &P, b: &P) -> P { P { x: a.x + b.x, y: a.y + b.y } }
fn main() {
    let p = P { x: 1, y: 2 };
    let q = P { x: 10, y: 20 };
    let r = add(&p, &q);
    println!("{} {}", r.x, r.y);
}
