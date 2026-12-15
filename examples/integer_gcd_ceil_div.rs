use competition::{ceil_div, gcd};

/// 分数 p/q を約分し、分子・分母と切り上げた整数を返す。q は正、p は i64::MIN 以外。
fn solve(input: &str) -> (i64, i64, i64) {
    let mut tokens = input.split_whitespace();
    let p: i64 = tokens.next().unwrap().parse().unwrap();
    let q: i64 = tokens.next().unwrap().parse().unwrap();
    let g = gcd(p, q);
    (p / g, q / g, ceil_div(p, q))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (p, q, rounded) = solve(&input);
    println!("{p} {q} {rounded}");
}
