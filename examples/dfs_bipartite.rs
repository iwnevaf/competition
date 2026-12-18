use competition::Graph;

fn solve(input: &str) -> bool {
    let mut tokens = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let g = Graph::undirected(
        n,
        (0..m).map(|_| (tokens.next().unwrap(), tokens.next().unwrap())),
    );
    let tree = g.dfs(0..n);
    let color: Vec<_> = tree.depth.into_iter().map(|d| d.unwrap() % 2).collect();
    (0..n).all(|u| g.neighbors(u).all(|v| color[u] != color[v]))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", if solve(&input) { "Yes" } else { "No" });
}
