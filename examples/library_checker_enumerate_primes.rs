use competition::primes_up_to;
use std::fmt::Write;

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|token| token.parse::<usize>().unwrap());
    let [n, a, b] = std::array::from_fn(|_| tokens.next().unwrap());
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
    print!("{}", solve(&input));
}
