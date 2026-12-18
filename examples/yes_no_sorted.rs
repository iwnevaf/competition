use competition::{DisplayLine, YesNo};

/// 数列が昇順に並んでいるかを `Yes` / `No` で答える。
fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let a: Vec<i64> = tokens.take(n).map(|t| t.parse().unwrap()).collect();
    a.windows(2).all(|w| w[0] <= w[1]).yes_no().println();
}
