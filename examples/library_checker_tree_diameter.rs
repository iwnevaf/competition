use competition::Graph;

fn solve(input: &str) -> (u64, Vec<usize>) {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let edges: Vec<(usize, usize, u64)> = (1..n)
        .map(|_| {
            (
                tokens.next().unwrap().parse().unwrap(),
                tokens.next().unwrap().parse().unwrap(),
                tokens.next().unwrap().parse().unwrap(),
            )
        })
        .collect();
    let g = Graph::undirected(n, &edges);
    let farthest = |root| {
        let tree = g.dfs([root]);
        let mut distance = vec![0u64; n];
        for &v in &tree.preorder[1..] {
            let p = tree.parent[v].unwrap();
            distance[v] = distance[p] + edges[tree.parent_edge[v].unwrap()].2;
        }
        let v = (0..n).max_by_key(|&v| distance[v]).unwrap();
        (distance[v], v, tree)
    };
    let (_, x, _) = farthest(0);
    let (length, y, tree) = farthest(x);
    (length, tree.path_to(y).unwrap())
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (length, path) = solve(&input);
    println!("{length} {}", path.len());
    println!(
        "{}",
        path.iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
}
