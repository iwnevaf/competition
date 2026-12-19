use competition::PrefixSums;
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let _n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let s = tokens.next().unwrap();
    let counts = PrefixSums::from_unsigned(s.bytes().map(|b| usize::from(b == b'a')));
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let l: usize = tokens.next().unwrap().parse().unwrap();
        let r: usize = tokens.next().unwrap().parse().unwrap();
        writeln!(out, "{}", counts.fold(l..r))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
