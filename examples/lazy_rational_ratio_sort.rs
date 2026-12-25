use competition::{LazyRational, Rational, Scanner};
use std::cmp::Reverse;

type L = LazyRational<i64>;
type Q = Rational<i64>;

/// 品物 (v_i, w_i) を比 v_i / w_i の大きい順に並べた番号（1 始まり）と、最大の比を既約分数で返す。
/// 0 <= v_i <= 10^9、1 <= w_i <= 10^9 なので、比較の交差積は i64 に収まる。比が等しい品物は番号順。
fn solve(sc: &mut Scanner) -> (Vec<usize>, Q) {
    let n = sc.usize();
    let items = sc.vec(n, |sc| (sc.i64(), sc.i64()));
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| Reverse(L::new(items[i].0, items[i].1)));
    let (v, w) = items[order[0]];
    let best = Q::from(L::new(v, w));
    (order.into_iter().map(|i| i + 1).collect(), best)
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (order, best) = solve(&mut Scanner::new(input));
    let order: Vec<String> = order.iter().map(ToString::to_string).collect();
    println!("{}", order.join(" "));
    println!("{best}");
}
