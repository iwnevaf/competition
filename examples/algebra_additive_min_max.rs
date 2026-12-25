use competition::{Additive, Max, Min, Monoid, Scanner, binary_pow};

/// 配列の総和・最小・最大と、総和を `k` 回足した値を返す。
fn solve(sc: &mut Scanner) -> (i64, i64, i64, i64) {
    let (n, k) = (sc.usize(), sc.u64());
    let a = sc.i64s(n);

    let (add, min, max) = (Additive::<i64>::new(), Min::<i64>::new(), Max::<i64>::new());
    let sum = a.iter().fold(add.identity(), |x, y| add.op(&x, y));
    let smallest = a.iter().fold(min.identity(), |x, y| min.op(&x, y));
    let largest = a.iter().fold(max.identity(), |x, y| max.op(&x, y));
    (sum, smallest, largest, binary_pow(sum, k, add))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (sum, smallest, largest, repeated) = solve(&mut Scanner::new(input));
    println!("{sum} {smallest} {largest} {repeated}");
}
