use competition::{DisplayLine, IndexOrMinusOne};

/// クエリごとに、値が最初に現れる添字（0 始まり）または -1 を 1 行に空白区切りで出力する。
fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let a: Vec<i64> = tokens
        .by_ref()
        .take(n)
        .map(|t| t.parse().unwrap())
        .collect();
    let queries: Vec<i64> = tokens.take(q).map(|t| t.parse().unwrap()).collect();
    let line = queries
        .iter()
        .map(|&x| a.iter().position(|&v| v == x).to_string_or_minus_one())
        .collect::<Vec<_>>()
        .join(" ");
    line.println();
}
