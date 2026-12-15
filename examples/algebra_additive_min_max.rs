use competition::{Additive, Max, Min, Monoid, binary_pow};

/// 配列の総和・最小・最大と、総和を `k` 回足した値を返す。
fn solve(input: &str) -> (i64, i64, i64, i64) {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let k: u64 = tokens.next().unwrap().parse().unwrap();
    let a: Vec<i64> = tokens.take(n).map(|token| token.parse().unwrap()).collect();

    let (add, min, max) = (Additive::<i64>::new(), Min::<i64>::new(), Max::<i64>::new());
    let sum = a.iter().fold(add.identity(), |x, y| add.op(&x, y));
    let smallest = a.iter().fold(min.identity(), |x, y| min.op(&x, y));
    let largest = a.iter().fold(max.identity(), |x, y| max.op(&x, y));
    (sum, smallest, largest, binary_pow(sum, k, add))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (sum, smallest, largest, repeated) = solve(&input);
    println!("{sum} {smallest} {largest} {repeated}");
}
