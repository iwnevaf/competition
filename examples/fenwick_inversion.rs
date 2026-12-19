use competition::{AddAtExt, Additive, FenwickTree, compress};

fn solve(input: &str) -> usize {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<i64>().unwrap());
    let n = tokens.next().unwrap() as usize;
    let (ranks, comp) = compress(tokens.take(n));
    let mut seen = FenwickTree::with_len(comp.len(), Additive::<usize>::new());
    let mut answer = 0;
    for (i, &x) in ranks.iter().enumerate() {
        answer += i - seen.prefix_fold(x + 1);
        seen.add_at(x, 1);
    }
    answer
}

fn main() -> std::io::Result<()> {
    println!("{}", solve(&std::io::read_to_string(std::io::stdin())?));
    Ok(())
}
