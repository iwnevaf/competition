use competition::{ChmaxAtExt, FenwickTree, Max, Scanner, compress};

fn solve(sc: &mut Scanner) -> i64 {
    let n = sc.usize();
    let (ranks, comp) = compress(sc.i64s(n));
    let mut best = FenwickTree::with_len(comp.len(), Max::<i64>::new());
    for (&x, w) in ranks.iter().zip(sc.i64s(n)) {
        let sum = best.prefix_fold(x).max(0) + w;
        best.chmax_at(x, sum);
    }
    best.prefix_fold(comp.len()).max(0)
}

fn main() -> std::io::Result<()> {
    println!(
        "{}",
        solve(&mut Scanner::new(
            std::io::read_to_string(std::io::stdin())?
        ))
    );
    Ok(())
}
