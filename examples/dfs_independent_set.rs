use competition::{Graph, Scanner};

fn solve(sc: &mut Scanner) -> u64 {
    let n = sc.usize();
    let mut dp = sc.vec(n, |sc| (0u64, sc.u64()));
    let edges = (1..n).map(|_| (sc.usize(), sc.usize()));
    let tree = Graph::undirected(n, edges).dfs([0]);
    for v in tree.postorder {
        if let Some(p) = tree.parent[v] {
            let (skip, take) = dp[v];
            dp[p].0 += skip.max(take);
            dp[p].1 += skip;
        }
    }
    dp[0].0.max(dp[0].1)
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}
