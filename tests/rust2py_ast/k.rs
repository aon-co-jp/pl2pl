use std::collections::HashMap;

struct Item { name: String, price: u32, tags: Vec<String> }

impl Item {
    fn has(&self, t: &str) -> bool { self.tags.iter().any(|x| x == t) }
}

fn total(items: &[Item]) -> u32 { items.iter().map(|i| i.price).sum() }

fn first_long<'a>(v: &[&'a str]) -> Option<&'a str> {
    for s in v { if s.len() > 3 { return Some(s); } }
    None
}

fn main() {
    let items = vec![
        Item { name: "tea".into(), price: 120, tags: vec!["hot".to_string()] },
        Item { name: "ice".to_string(), price: 200, tags: vec![] },
    ];
    println!("{}", total(&items));
    for i in items.iter().filter(|i| i.has("hot")) { println!("{}", i.name); }
    let best = items.iter().max_by_key(|i| i.price).unwrap();
    println!("{}", best.name);
    let mut count: HashMap<char, usize> = HashMap::new();
    for c in "banana".chars() { *count.entry(c).or_default() += 1; }
    let mut pairs: Vec<(char, usize)> = count.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (c, n) in &pairs { println!("{c}{n}"); }
    match first_long(&["ab", "abcd", "xyzzy"]) { Some(s) => println!("{s}"), None => println!("none") }
    let nested = vec![vec![1, 2], vec![3]];
    let flat: Vec<i32> = nested.into_iter().flatten().collect();
    println!("{:?}", flat);
    let m = flat.iter().map(|x| *x as f64).sum::<f64>() / flat.len() as f64;
    println!("{m}");
    println!("{}", flat.iter().any(|&x| x == 3) && !flat.is_empty());
    let mut grid = vec![vec![0; 3]; 2];
    grid[0][1] = 7;
    println!("{:?}", grid);
    let it = "k=v; x".split(';').next().unwrap();
    println!("{it}");
    println!("{}", format!("{:>4}", -5));
}
