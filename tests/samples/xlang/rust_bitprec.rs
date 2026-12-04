fn main() {
    let a: i32 = 6;
    let b: i32 = 3;
    if a & 1 == 0 {
        println!("even");
    }
    if a | b != 7 && b ^ 1 > 1 {
        println!("x");
    } else {
        println!("y {}", a & b);
    }
    if 4 < a & 5 {
        println!("big");
    }
    let c = (a & 2 == 2) && !(b & 1 == 0);
    if c {
        println!("{} {} {}", a << 1 | 1, a + b & 4, a & b | 8 ^ 1);
    }
}
