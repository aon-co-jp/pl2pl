fn main() {
    let xs: [f64; 6] = [0.5, 1.5, 2.5, -0.5, -2.5, 2.4];
    for x in xs {
        println!("{} {} {} {} {}", x.round(), x.floor(), x.ceil(), x.trunc(), x.abs());
    }
    let a: i64 = -7;
    let b: i64 = 2;
    println!("{} {} {} {}", a / b, a % b, a.rem_euclid(b), a.div_euclid(b));
    println!("{} {} {}", a.abs(), a.signum(), a.max(b).min(10));
    println!("{:.3} {:.0} {:.0}", 2.0f64.sqrt(), 2.5f64, 3.5f64);
    println!("{:>6}|{:<6}|{:^6}|{:06.2}|{:+}", 42, "ab", "cd", -3.5, 7);
    println!("{}", i64::from(true) + 'a' as i64);
    let s = "héllo, wörld";
    println!("{} {}", s.len(), s.chars().count());
    println!("{:?}", s.find("llo"));
    for (i, w) in s.split_whitespace().enumerate().collect::<Vec<_>>().into_iter().rev() {
        println!("{i}:{w}");
    }
}
