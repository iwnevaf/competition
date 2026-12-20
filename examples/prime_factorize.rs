use competition::SpfSieve;
use std::fmt::Write;

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|token| token.parse::<usize>().unwrap());
    let q = tokens.next().unwrap();
    let sieve = SpfSieve::new(10_000_000);

    let mut output = String::new();
    for x in tokens.take(q) {
        let factors = sieve.factorize(x);
        let count: u32 = factors.iter().map(|&(_, e)| e).sum();
        write!(output, "{count}").unwrap();
        for (p, e) in factors {
            for _ in 0..e {
                write!(output, " {p}").unwrap();
            }
        }
        output.push('\n');
    }
    output
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&input));
}
