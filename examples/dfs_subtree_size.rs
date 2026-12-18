use competition::{Graph, dfs};

fn solve(input: &str) -> Vec<usize> {
    let mut tokens = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let root = tokens.next().unwrap();
    let g = Graph::undirected(
        n,
        (1..n).map(|_| (tokens.next().unwrap(), tokens.next().unwrap())),
    );
    let tree = dfs(&g, [root]);
    let mut size = vec![1; n];
    for v in tree.postorder {
        if let Some(p) = tree.parent[v] {
            size[p] += size[v];
        }
    }
    size
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!(
        "{}",
        solve(&input)
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
}
