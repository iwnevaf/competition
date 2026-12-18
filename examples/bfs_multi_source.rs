use competition::Graph;

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let k = tokens.next().unwrap();
    let sources: Vec<_> = tokens.by_ref().take(k).collect();
    let edges = (0..m).map(|_| (tokens.next().unwrap(), tokens.next().unwrap()));
    let g = Graph::undirected(n, edges);
    g.bfs(sources)
        .dist
        .into_iter()
        .map(|d| d.map_or(-1, |x| x as i64).to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
