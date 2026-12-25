use competition::{Graph, Scanner};

fn solve(sc: &mut Scanner) -> String {
    let (n, m, s, t) = (sc.usize(), sc.usize(), sc.usize(), sc.usize());
    let g = Graph::directed(n, (0..m).map(|_| (sc.usize(), sc.usize(), sc.u64())));
    use std::fmt::Write;
    let Some(r) = g.dijkstra_to([s], t) else {
        return "-1".to_string();
    };
    let path = r.path();
    let mut out = format!("{} {}", r.dist, path.len() - 1);
    for e in path.windows(2) {
        write!(out, "\n{} {}", e[0], e[1]).unwrap();
    }
    out
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}
