use competition::{Graph, IndexOrMinusOne, Scanner, zero_one_bfs};

fn solve(sc: &mut Scanner) -> String {
    let (n, m, directed, s) = (sc.usize(), sc.usize(), sc.usize() == 1, sc.usize());
    let edges = (0..m).map(|_| (sc.usize(), sc.usize(), sc.u8()));
    let g = if directed {
        Graph::directed(n, edges)
    } else {
        Graph::undirected(n, edges)
    };
    zero_one_bfs(&g, [s])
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
