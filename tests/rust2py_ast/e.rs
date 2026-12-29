use std::time::Duration;

const STEP: Duration = Duration::from_secs(90);
const WAIT: Duration = Duration::from_millis(2500);

fn main() {
    use std::time::Instant;
    const LIMIT: u64 = 3 * 4;
    let start = Instant::now();
    println!("{}", LIMIT);
    println!("{} {}", STEP.as_secs(), WAIT.as_millis());
    println!("{}", start.elapsed().as_secs());
}
