use competition::*;

/// 3 つの整数の最大値と最小値の差を求める。
fn solve(sc: &mut Scanner) -> i64 {
    let v = sc.i64s(3);
    max(v[0], max(v[1], v[2])) - min(v[0], min(v[1], v[2]))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}

#[cfg(test)]
mod tests {
    use super::{Scanner, solve};

    #[test]
    fn range_of_three() {
        assert_eq!(solve(&mut Scanner::new("3 1 4")), 3);
        assert_eq!(solve(&mut Scanner::new("5 5 5")), 0);
        assert_eq!(solve(&mut Scanner::new("-2 7 0")), 9);
    }
}
