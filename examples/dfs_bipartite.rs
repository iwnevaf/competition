use competition::{Graph, Scanner, YesNo};

fn solve(sc: &mut Scanner) -> &'static str {
    let (n, m) = (sc.usize(), sc.usize());
    let g = Graph::undirected(n, (0..m).map(|_| (sc.usize(), sc.usize())));
    let tree = g.dfs(0..n);
    let color: Vec<_> = tree.depth.into_iter().map(|d| d.unwrap() % 2).collect();
    (0..n)
        .all(|u| g.neighbors(u).all(|v| color[u] != color[v]))
        .yes_no()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}
