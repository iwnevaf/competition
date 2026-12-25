use competition::{Scanner, ceil_div, gcd};

/// 分数 p/q を約分し、分子・分母と切り上げた整数を返す。q は正、p は i64::MIN 以外。
fn solve(sc: &mut Scanner) -> (i64, i64, i64) {
    let (p, q) = (sc.i64(), sc.i64());
    let g = gcd(p, q);
    (p / g, q / g, ceil_div(p, q))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (p, q, rounded) = solve(&mut Scanner::new(input));
    println!("{p} {q} {rounded}");
}
