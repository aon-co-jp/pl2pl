fn main(){
    let v = vec!["a\n\"q\"\\".to_string(), "é".to_string()];
    println!("{:?}", v);
    println!("{:?}", (1, "x", true));
    for c in "aB1 _".chars() { println!("{} {} {} {} {} {}", c.is_alphabetic(), c.is_numeric(), c.is_alphanumeric(), c.is_whitespace(), c.is_uppercase(), c.is_lowercase()); }
}
