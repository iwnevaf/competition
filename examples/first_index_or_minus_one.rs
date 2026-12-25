use competition::{DisplayLine, IndexOrMinusOne, Scanner};

/// `x` 以上になる最初の添字（0 始まり）を出力する。なければ -1。
fn solve(sc: &mut Scanner) {
    let (n, x) = (sc.usize(), sc.i64());
    let a = sc.i64s(n);
    a.iter()
        .position(|&v| v >= x)
        .to_signed_or_minus_one()
        .println();
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    solve(&mut Scanner::new(input));
}
