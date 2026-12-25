use competition::{AddAtExt, Additive, FenwickTree, Scanner, compress};

fn solve(sc: &mut Scanner) -> usize {
    let n = sc.usize();
    let (ranks, comp) = compress(sc.i64s(n));
    let mut seen = FenwickTree::with_len(comp.len(), Additive::<usize>::new());
    let mut answer = 0;
    for (i, &x) in ranks.iter().enumerate() {
        answer += i - seen.prefix_fold(x + 1);
        seen.add_at(x, 1);
    }
    answer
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
