use competition::PrefixSums;
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let values = tokens.by_ref().take(n).map(|t| t.parse::<u64>().unwrap());
    let a = PrefixSums::from_unsigned(values);
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let l: usize = tokens.next().unwrap().parse().unwrap();
        let r: usize = tokens.next().unwrap().parse().unwrap();
        writeln!(out, "{}", a.fold(l..r))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
