//! 変換した COBOL プログラムを名前で 1 つ実行し、出力を標準出力へ書く。
fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    match cobol_to_out::PROGRAMS.iter().find(|(n, _)| *n == name) {
        Some((_, run)) => print!("{}", run()),
        None => std::process::exit(2),
    }
}
