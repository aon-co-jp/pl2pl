#[derive(Debug)]
enum Op { Add(i64, i64), Neg { v: i64 }, Stop }

fn run(op: &Op) -> Result<i64, String> {
    Ok(match op {
        Op::Add(a, b) => a + b,
        Op::Neg { v } => -v,
        Op::Stop => return Err("stop".to_string()),
    })
}

fn chain(s: &str) -> Result<i64, String> {
    let n: i64 = s.parse().map_err(|_| "nan".to_string())?;
    if n < 0 { return Err(format!("negative {n}")); }
    Ok(n * 2)
}

struct Acc { log: Vec<String> }
impl Acc {
    fn note(&mut self, s: impl Into<String>) { self.log.push(s.into()); }
}

fn main() {
    for op in [Op::Add(2, 3), Op::Neg { v: 4 }, Op::Stop] {
        match run(&op) { Ok(v) => println!("{v}"), Err(e) => println!("err {e}") }
    }
    for s in ["4", "-1", "q"] {
        match chain(s) { Ok(v) => println!("{v}"), Err(e) => println!("{e}") }
    }
    let mut a = Acc { log: Vec::new() };
    a.note("x");
    a.note(String::from("y"));
    println!("{}", a.log.join(";"));
    let v = vec![1, 2, 3, 4, 5, 6];
    let (even, odd): (Vec<i64>, Vec<i64>) = v.iter().partition(|x| *x % 2 == 0);
    println!("{} {}", even.len(), odd[0]);
    let s: String = "abc".chars().rev().collect();
    println!("{s}");
    let total = 0;
    println!("{total}");
    println!("{}", v.iter().skip_while(|x| **x < 3).take_while(|x| **x < 6).count());
    let chunks: Vec<i64> = v.chunks(4).map(|c| c.iter().sum()).collect();
    println!("{} {}", chunks[0], chunks[1]);
}
