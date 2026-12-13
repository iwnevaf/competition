use competition::BinarySearchRangeExt;
use std::io::{self, Write};

fn solve(a: u64, k: u32) -> u64 {
    let limit = u128::from(a);
    let root = (0..limit + 1)
        .last_true(|base: u128| base.checked_pow(k).is_some_and(|power| power <= limit))
        .unwrap();
    u64::try_from(root).unwrap()
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut tokens = input.split_whitespace();
    let cases: usize = tokens.next().unwrap().parse().unwrap();
    let mut output = io::BufWriter::new(io::stdout().lock());
    for _ in 0..cases {
        let a = tokens.next().unwrap().parse().unwrap();
        let k = tokens.next().unwrap().parse().unwrap();
        writeln!(output, "{}", solve(a, k))?;
    }
    output.flush()
}
