use competition::PrefixSumsExt;
use std::io::{self, Write};

fn solve(input: &str) -> Vec<i64> {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let prefix = tokens
        .by_ref()
        .take(n)
        .map(|token| token.parse::<i64>().unwrap())
        .prefix_sums(0);

    (0..q)
        .map(|_| {
            let l: usize = tokens.next().unwrap().parse().unwrap();
            let r: usize = tokens.next().unwrap().parse().unwrap();
            prefix[r] - prefix[l]
        })
        .collect()
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = io::BufWriter::new(io::stdout().lock());
    for answer in solve(&input) {
        writeln!(output, "{answer}")?;
    }
    output.flush()
}
