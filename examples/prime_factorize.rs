use competition::{Scanner, SpfSieve};
use std::fmt::Write;

fn solve(sc: &mut Scanner) -> String {
    let q = sc.usize();
    let sieve = SpfSieve::new(10_000_000);

    let mut output = String::new();
    for _ in 0..q {
        let factors = sieve.factorize(sc.usize());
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
    print!("{}", solve(&mut Scanner::new(input)));
}
