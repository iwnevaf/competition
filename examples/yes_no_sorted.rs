use competition::{DisplayLine, Scanner, YesNo};

/// 数列が昇順に並んでいるかを `Yes` / `No` で答える。
fn solve(sc: &mut Scanner) {
    let n = sc.usize();
    let a = sc.i64s(n);
    a.windows(2).all(|w| w[0] <= w[1]).yes_no().println();
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    solve(&mut Scanner::new(input));
}
