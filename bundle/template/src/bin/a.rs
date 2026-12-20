use competition::*;
use std::io;

fn solve(input: &str) {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<u64>().unwrap());
    let a = tokens.next().unwrap();
    let b = tokens.next().unwrap();
    println!("{}", gcd(a, b));
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?);
    Ok(())
}
