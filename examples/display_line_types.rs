use competition::DisplayLine;
use std::fmt;

struct Point(i64, i64);

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}

/// 整数 n を読み、さまざまな `Display` の値を `println` で出力する。
fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let n: i64 = input.trim().parse().unwrap();
    n.println();
    (n as f64 / 4.0).println();
    format!("n={n}").println();
    'x'.println();
    "日本語".println();
    "".println();
    Point(n, -n).println();
}
