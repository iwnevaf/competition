use competition::Rational;
use std::collections::HashSet;

type Q = Rational<i64>;

/// Σ 1/a_i を既約分数で求め、原点と点 (a_i, i) を結ぶ直線の傾きの種類数も数える。
/// 1 <= a_i <= 40 なので、分母 lcm(a_i) <= lcm(1..40) は i64 に収まる。
fn solve(input: &str) -> (Q, usize) {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let a: Vec<i64> = (0..n)
        .map(|_| tokens.next().unwrap().parse().unwrap())
        .collect();
    let sum: Q = a.iter().map(|&x| Q::new(1, x)).sum();
    let slopes: HashSet<Q> = (1..).zip(&a).map(|(i, &x)| Q::new(i, x)).collect();
    (sum, slopes.len())
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (sum, kinds) = solve(&input);
    println!("{} {}", sum.numer(), sum.denom());
    println!("{kinds}");
}
