use competition::{DisplayLine, IndexOrMinusOne};

/// `x` 以上になる最初の添字（0 始まり）を出力する。なければ -1。
fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let x: i64 = tokens.next().unwrap().parse().unwrap();
    let a: Vec<i64> = tokens.take(n).map(|t| t.parse().unwrap()).collect();
    a.iter()
        .position(|&v| v >= x)
        .to_signed_or_minus_one()
        .println();
}
