use competition::Graph;

fn solve(input: &str) -> String {
    let mut tokens = input.split_whitespace();
    let mut read = || tokens.next().unwrap().parse::<usize>().unwrap();
    let (n, m) = (read(), read());
    let (s, t) = (read(), read());
    let g = Graph::directed(n, (0..m).map(|_| (read(), read(), read() as u64)));
    g.dijkstra_distance([s], t)
        .map_or_else(|| "-1".to_string(), |x| x.to_string())
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
