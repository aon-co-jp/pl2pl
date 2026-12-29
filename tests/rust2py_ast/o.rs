fn main(){
    let v: Vec<i64> = (1..=10).collect();
    println!("{}", v.iter().filter(|x| *x % 2 == 0).map(|x| x*x).sum::<i64>());
    println!("{:?}", v.chunks(3).collect::<Vec<_>>());
    println!("{:?}", v.windows(9).collect::<Vec<_>>());
    println!("{:?}", v.iter().rev().step_by(3).collect::<Vec<_>>());
    println!("{}", v.iter().position(|&x| x==4).unwrap());
    println!("{}", v.iter().any(|&x| x>9));
    println!("{}", v.iter().max().unwrap());
    let (a,b): (Vec<i64>,Vec<i64>) = v.iter().partition(|&&x| x>5);
    println!("{:?} {:?}",a,b);
    println!("{}", v.iter().fold(0,|s,x| s*2+x));
    println!("{:?}", v.iter().take_while(|&&x| x<4).collect::<Vec<_>>());
    println!("{:?}", v.iter().skip_while(|&&x| x<8).collect::<Vec<_>>());
}
