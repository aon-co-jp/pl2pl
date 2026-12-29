#[derive(Debug, Clone, Copy, PartialEq)]
struct P { x: i64, y: i64 }

fn shift(mut p: P) -> P { p.x += 1; p }

fn split(n: i64) -> (i64, i64) { (n / 10, n % 10) }

fn main() {
    let a = P { x: 1, y: 2 };
    let b = shift(a);
    println!("{} {} {} {}", a.x, a.y, b.x, a == b);
    let (t, u) = split(47);
    println!("{t} {u}");
    match split(-25) {
        (0, _) => println!("zero"),
        (t, u) if u < 0 => println!("neg {t} {u}"),
        (t, _) => println!("other {t}"),
    }
    let mut ps = vec![P { x: 3, y: 1 }, P { x: 1, y: 9 }, P { x: 2, y: 5 }];
    ps.sort_by_key(|p| p.x);
    for (i, p) in ps.iter().enumerate() { println!("{i}:{},{}", p.x, p.y); }
    ps.sort_by(|a, b| b.y.cmp(&a.y));
    println!("{}", ps[0].y);
    let mut copy = ps.clone();
    copy[0].y = 100;
    println!("{} {}", ps[0].y, copy[0].y);
    let mut q = ps[0];
    q.x = 50;
    println!("{} {}", ps[0].x, q.x);
    let s = "abc,def,,g";
    let parts: Vec<&str> = s.split(',').collect();
    println!("{} [{}]", parts.len(), parts.join("|"));
    let v: Vec<u32> = (1..=5).map(|x| x * x).rev().collect();
    for x in &v { print!("{x} "); }
    println!();
    let odd = v.iter().filter(|x| *x % 2 == 1).count();
    println!("{odd} {}", v.contains(&16));
    let mut n = 0u64;
    loop { n += 1; if n >= 3 { break; } }
    println!("{n}");
    let label = if n > 2 { "big" } else { "small" };
    println!("{label} {}", &label[0..2]);
}
