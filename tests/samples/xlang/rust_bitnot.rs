fn main() {
    let mut a: i32 = 6;
    let b = !a;
    println!("{} {}", b, !(a + 1));
    a = !a;
    if !(a > 0) {
        println!("{}", a);
    }
    let done: bool = false;
    if !done {
        println!("{} {}", !!a, !12);
    }
    for i in 0..3 {
        println!("{}", !i);
    }
}
