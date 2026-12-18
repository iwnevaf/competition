use competition::Graph;

fn solve(input: &str) -> String {
    let mut tokens = input.split_whitespace();
    let mut read = || tokens.next().unwrap().parse::<usize>().unwrap();
    let (n, m) = (read(), read());
    let (s, t) = (read(), read());
    let g = Graph::directed(n, (0..m).map(|_| (read(), read(), read() as u64)));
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
    println!("{}", solve(&input));
}
