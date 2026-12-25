use competition::{Graph, IndexOrMinusOne, Scanner};
use std::fmt::Write;

fn solve(sc: &mut Scanner) -> String {
    let (n, m, k) = (sc.usize(), sc.usize(), sc.usize());
    let hospitals = sc.usizes(k);
    let g = Graph::undirected(n, (0..m).map(|_| (sc.usize(), sc.usize(), sc.u64())));
    let mut out = String::new();
    for d in g.dijkstra_distances(hospitals) {
        writeln!(out, "{}", d.to_signed_or_minus_one()).unwrap();
    }
    out
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&mut Scanner::new(input)));
}
