use competition::Graph;
use std::fmt::Write;

fn solve(input: &str) -> String {
    let mut tokens = input.split_whitespace();
    let mut read = || tokens.next().unwrap().parse::<usize>().unwrap();
    let (n, m) = (read(), read());
    let k = read();
    let hospitals: Vec<_> = (0..k).map(|_| read()).collect();
    let g = Graph::undirected(n, (0..m).map(|_| (read(), read(), read() as u64)));
    let mut out = String::new();
    for d in g.dijkstra_distances(hospitals) {
        match d {
            Some(d) => writeln!(out, "{d}").unwrap(),
            None => out.push_str("-1\n"),
        }
    }
    out
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&input));
}
