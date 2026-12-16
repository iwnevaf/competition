use competition::{LazyRational, Rational};
use std::cmp::Reverse;

type L = LazyRational<i64>;
type Q = Rational<i64>;

/// 品物 (v_i, w_i) を比 v_i / w_i の大きい順に並べた番号（1 始まり）と、最大の比を既約分数で返す。
/// 0 <= v_i <= 10^9、1 <= w_i <= 10^9 なので、比較の交差積は i64 に収まる。比が等しい品物は番号順。
fn solve(input: &str) -> (Vec<usize>, Q) {
    let mut tokens = input.split_whitespace();
    let mut next = || -> i64 { tokens.next().unwrap().parse().unwrap() };
    let n = next() as usize;
    let items: Vec<(i64, i64)> = (0..n).map(|_| (next(), next())).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| Reverse(L::new(items[i].0, items[i].1)));
    let (v, w) = items[order[0]];
    let best = Q::from(L::new(v, w));
    (order.into_iter().map(|i| i + 1).collect(), best)
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (order, best) = solve(&input);
    let order: Vec<String> = order.iter().map(ToString::to_string).collect();
    println!("{}", order.join(" "));
    println!("{best}");
}
