#[path = "../src/portable.rs"]
mod portable;

fn main() {
    if let Err(e) = portable::run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
