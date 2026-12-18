use competition::Graph;

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());
    let mut read = || tokens.next().unwrap();
    let (n, m, s, t) = (read(), read(), read(), read());
    let edges = (0..m).map(|_| (read(), read(), u8::try_from(read()).unwrap()));
    let g = Graph::directed(n, edges);
    g.zero_one_bfs_distance([s], t)
        .map_or(-1, |d| d as i64)
        .to_string()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
