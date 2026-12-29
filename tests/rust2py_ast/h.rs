#[derive(Debug, Clone, Copy)]
struct P { x: i64 }

fn bump(v: &mut Vec<i64>) { v.push(9); }

fn find(v: &[i64], n: i64) -> Option<usize> { v.iter().position(|x| *x == n) }

fn main() {
    let mut v = vec![1, 2];
    bump(&mut v);
    println!("{} {:?}", v.len(), v);
    println!("{:?} {:?}", find(&v, 9), find(&v, 7));
    println!("{}", 2i64.pow(10));
    println!("{}", u64::MAX);
    println!("{}", i32::MAX as i64 + 1);
    let arr = [P { x: 1 }, P { x: 2 }];
    let mut first = arr[0];
    first.x = 10;
    let mut second = first;
    second.x = 20;
    println!("{} {} {}", arr[0].x, first.x, second.x);
    let mut list = vec![P { x: 5 }];
    let item = list[0];
    list[0].x = 6;
    println!("{} {}", item.x, list[0].x);
    for mut p in arr { p.x += 100; println!("{}", p.x); }
    println!("{}", arr[1].x);
    let f = 7.0_f64 / 2.0;
    println!("{f} {} {}", f.floor(), 10.0_f64 / 0.0);
    println!("{}", -5_i64 as u32);
    println!("{}", 3.9_f64 as i64);
    println!("{}", (-3.9_f64) as i64);
}
