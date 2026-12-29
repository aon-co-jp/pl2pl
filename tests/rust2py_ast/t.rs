fn main(){
    println!("{}", "x".parse::<i64>().is_err());
    println!("{}", "5".parse::<i64>().is_ok());
    for d in [0i64, 2, -2] {
        println!("{:?} {:?}", 7i64.checked_div(d), (-7i64).checked_rem(d));
    }
    println!("{}", 9i64.checked_div(3).unwrap_or(0));
}
