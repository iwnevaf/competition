use competition::{Scanner, primes_up_to};
use std::fmt::Write;

fn solve(sc: &mut Scanner) -> String {
    let (n, a, b) = (sc.usize(), sc.usize(), sc.usize());
    let primes = primes_up_to(n);
    let selected: Vec<usize> = primes.iter().copied().skip(b).step_by(a).collect();

    let mut output = format!("{} {}\n", primes.len(), selected.len());
    for p in selected {
        write!(output, "{p} ").unwrap();
    }
    output.push('\n');
    output
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&mut Scanner::new(input)));
}
