use competition::{Graph, Scanner};

fn solve(sc: &mut Scanner) -> (u64, Vec<usize>) {
    let n = sc.usize();
    let edges = sc.vec(n - 1, |sc| (sc.usize(), sc.usize(), sc.u64()));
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
    let (length, path) = solve(&mut Scanner::new(input));
    println!("{length} {}", path.len());
    println!(
        "{}",
        path.iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
}
