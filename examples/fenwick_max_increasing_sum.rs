use competition::{ChmaxAtExt, FenwickTree, Max, compress};

fn solve(input: &str) -> i64 {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<i64>().unwrap());
    let n = tokens.next().unwrap() as usize;
    let (ranks, comp) = compress(tokens.by_ref().take(n));
    let mut best = FenwickTree::with_len(comp.len(), Max::<i64>::new());
    for (&x, w) in ranks.iter().zip(tokens) {
        let sum = best.prefix_fold(x).max(0) + w;
        best.chmax_at(x, sum);
    }
    best.prefix_fold(comp.len()).max(0)
}

fn main() -> std::io::Result<()> {
    println!("{}", solve(&std::io::read_to_string(std::io::stdin())?));
    Ok(())
}
