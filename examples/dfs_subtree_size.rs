use competition::{Graph, Scanner, dfs};

fn solve(sc: &mut Scanner) -> Vec<usize> {
    let (n, root) = (sc.usize(), sc.usize());
    let g = Graph::undirected(n, (1..n).map(|_| (sc.usize(), sc.usize())));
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
        solve(&mut Scanner::new(input))
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
}
