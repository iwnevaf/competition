use competition::{Graph, IndexOrMinusOne, Scanner};

fn solve(sc: &mut Scanner) -> String {
    let (n, m, k) = (sc.usize(), sc.usize(), sc.usize());
    let sources = sc.usizes(k);
    let edges = (0..m).map(|_| (sc.usize(), sc.usize()));
    let g = Graph::undirected(n, edges);
    g.bfs(sources)
        .dist
        .into_iter()
        .map(|d| d.to_string_or_minus_one())
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}
