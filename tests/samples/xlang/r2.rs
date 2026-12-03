fn main() {
    let mut total = 0;
    for i in 1..=20 {
        if i % 3 == 0 {
            continue;
        }
        if i > 10 {
            break;
        }
        total += i;
        println!("i={}", i);
    }
    let mut n = 0;
    while n < 100 {
        n += 1;
        if n == 6 {
            break
        }
    }
    println!("total={} n={}", total, n);
}
