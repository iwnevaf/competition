use competition::*;

/// 3 つの整数の最大値と最小値の差を求める。
fn solve(input: &str) -> i64 {
    let v: Vec<i64> = input
        .split_whitespace()
        .map(|t| t.parse().unwrap())
        .collect();
    max(v[0], max(v[1], v[2])) - min(v[0], min(v[1], v[2]))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn range_of_three() {
        assert_eq!(solve("3 1 4"), 3);
        assert_eq!(solve("5 5 5"), 0);
        assert_eq!(solve("-2 7 0"), 9);
    }
}
