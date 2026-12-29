use std::collections::{BTreeMap, HashSet, VecDeque};

struct Stack { items: Vec<i64> }
impl Stack {
    fn push(&mut self, v: i64) -> &mut Self { self.items.push(v); self }
    fn top(&self) -> Option<&i64> { self.items.last() }
}

fn kind(s: &str) -> u8 {
    match s { "a" | "b" => 1, "" => 2, other if other.len() > 2 => 3, _ => 0 }
}

fn main() {
    let mut s = Stack { items: vec![] };
    s.push(1);
    s.push(5);
    while let Some(x) = s.items.pop() { println!("pop {x}"); }
    println!("{}", s.top().is_none());
    for k in ["a", "", "abc", "zz"] { println!("{}", kind(k)); }
    let mut q = VecDeque::new();
    q.push_back(1);
    q.push_back(2);
    q.push_front(0);
    while let Some(x) = q.pop_front() { println!("q {x}"); }
    let mut seen = HashSet::new();
    for x in [1, 2, 1, 3, 2] { if seen.insert(x) { println!("new {x}"); } }
    let mut m = BTreeMap::new();
    for (i, w) in ["pear", "apple", "fig"].iter().enumerate() { m.insert(w.to_string(), i); }
    for (k, v) in &m { println!("{k} {v}"); }
    let base = 10;
    let add = |x: i64| x + base;
    println!("{}", add(5));
    let x = 5;
    let x = x * 2;
    { let x = "inner"; println!("{x}"); }
    println!("{x}");
    let _w = 6;
    println!("[{:>6}] [{:>3}]", 3, "a");
    println!("{}", "Hello World".split(' ').rev().collect::<Vec<_>>().join(" "));
    let digits: u32 = "a1b22".chars().filter(|c| c.is_ascii_digit()).map(|c| c.to_digit(10).unwrap()).sum();
    println!("{digits}");
    let mut v = vec![3, 1, 2];
    v.sort();
    v.reverse();
    println!("{}", v.iter().map(|n| n.to_string()).collect::<Vec<String>>().join(","));
    println!("{}", v.iter().fold(0, |acc, n| acc * 10 + n));
    let opt: Option<i64> = v.iter().copied().find(|n| *n < 2);
    println!("{}", opt.map_or(-1, |n| n * 100));
}
