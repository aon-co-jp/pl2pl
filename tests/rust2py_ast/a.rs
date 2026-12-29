use std::collections::HashMap;
#[derive(Debug, Clone)]
struct Item { name: String, qty: i64, price: f64 }
impl Item {
    fn new(name: &str, qty: i64, price: f64) -> Self { Item { name: name.to_string(), qty, price } }
    fn total(&self) -> f64 { self.qty as f64 * self.price }
    fn add(&mut self, n: i64) { self.qty += n; }
}
fn sum(v: &[Item]) -> f64 { let mut t = 0.0; for i in v.iter() { t += i.total(); } t }
fn main() {
    let mut items = vec![Item::new("apple", 3, 1.5), Item::new("pear", 2, 2.25)];
    items.push(Item::new("fig", 10, 0.1));
    items[0].add(4);
    let copy = items.clone();
    items[1].add(100);
    println!("{:.3} {:.3} {}", sum(&items), sum(&copy), items.len());
    let mut m: HashMap<String, i64> = HashMap::new();
    for it in &items { m.insert(it.name.clone(), it.qty); }
    match m.get("fig") { Some(q) => println!("fig {}", q), None => println!("none") }
    let big: Vec<i64> = items.iter().map(|i| i.qty).filter(|q| *q > 5).collect();
    println!("{:?} {}", big.len(), -7 / 2);
}
