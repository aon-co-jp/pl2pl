use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
enum Kind { Small, Big(i64) }

struct Counter { hits: HashMap<String, i64>, total: i64 }

impl Counter {
    fn new() -> Self { Counter { hits: HashMap::new(), total: 0 } }
    fn add(&mut self, k: &str) {
        *self.hits.entry(k.to_string()).or_insert(0) += 1;
        self.total += 1;
    }
}

fn classify(n: i64) -> Kind {
    match n { 0..=9 => Kind::Small, _ => Kind::Big(n * 2) }
}

fn parse(s: &str) -> Result<i64, String> {
    s.trim().parse::<i64>().map_err(|_| format!("bad: {s}"))
}

fn main() {
    let mut c = Counter::new();
    for w in "b a b c a b".split_whitespace() { c.add(w); }
    let mut keys: Vec<&String> = c.hits.keys().collect();
    keys.sort();
    for k in keys { println!("{k}={}", c.hits[k]); }
    println!("total {}", c.total);
    for n in [3, 12] {
        match classify(n) {
            Kind::Small => println!("small"),
            Kind::Big(v) => println!("big {v}"),
        }
    }
    for s in [" 42 ", "-7", "1_000", "x", "+5", "  "] {
        match parse(s) {
            Ok(v) => println!("ok {v}"),
            Err(e) => println!("{e}"),
        }
    }
    let v: Vec<i64> = vec![5, -3, 9, 0];
    println!("{} {}", v.iter().max().unwrap(), v.iter().min().unwrap());
    let total: i64 = v.iter().filter(|x| **x > 0).map(|x| x * x).sum();
    println!("{total}");
    println!("{} {}", -7 / 2, -7 % 2);
    let text = "héllo";
    println!("{} {}", text.len(), text.chars().count());
    println!("{:>6}|{:<4}|{:^5}|{:05}|{:.2}", "ab", 7, "c", 42, 3.14159);
    let mut i = 0;
    while i < 10 { i += 3; if i == 6 { continue; } if i > 8 { break; } println!("i {i}"); }
    let words = ["x", "yy", "zzz"];
    let joined = words.iter().map(|w| w.to_uppercase()).collect::<Vec<_>>().join("+");
    println!("{joined}");
    if let Some(p) = words.iter().position(|w| w.len() == 2) { println!("pos {p}"); }
}
