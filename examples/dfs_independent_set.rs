use competition::Graph;

fn solve(input: &str) -> u64 {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let mut dp: Vec<_> = tokens
        .by_ref()
        .take(n)
        .map(|w| (0u64, w.parse::<u64>().unwrap()))
        .collect();
    let edges = (1..n).map(|_| {
        (
            tokens.next().unwrap().parse::<usize>().unwrap(),
            tokens.next().unwrap().parse::<usize>().unwrap(),
        )
    });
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
    println!("{}", solve(&input));
}
