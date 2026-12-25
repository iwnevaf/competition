use competition::{Graph, Scanner};

fn solve(sc: &mut Scanner) -> String {
    let (n, m, s, t) = (sc.usize(), sc.usize(), sc.usize(), sc.usize());
    let edges = (0..m).map(|_| (sc.usize(), sc.usize(), sc.u8()));
    let g = Graph::directed(n, edges);
    match g.zero_one_bfs_to([s], t) {
        Some(result) => {
            let path = result.path();
            let vertices = path
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            format!("{}\n{vertices}", result.dist)
        }
        None => "-1".to_owned(),
    }
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}
