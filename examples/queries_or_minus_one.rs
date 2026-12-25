use competition::{DisplayLine, IndexOrMinusOne, Scanner};

/// クエリごとに、値が最初に現れる添字（0 始まり）または -1 を 1 行に空白区切りで出力する。
fn solve(sc: &mut Scanner) {
    let (n, q) = (sc.usize(), sc.usize());
    let a = sc.i64s(n);
    let line = sc
        .i64s(q)
        .iter()
        .map(|x| a.iter().position(|v| v == x).to_string_or_minus_one())
        .collect::<Vec<_>>()
        .join(" ");
    line.println();
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    solve(&mut Scanner::new(input));
}
