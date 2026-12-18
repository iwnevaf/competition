use competition::{Graph, zero_one_bfs};

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let directed = tokens.next().unwrap() == 1;
    let s = tokens.next().unwrap();
    let edges = (0..m).map(|_| {
        (
            tokens.next().unwrap(),
            tokens.next().unwrap(),
            u8::try_from(tokens.next().unwrap()).unwrap(),
        )
    });
    let g = if directed {
        Graph::directed(n, edges)
    } else {
        Graph::undirected(n, edges)
    };
    zero_one_bfs(&g, [s])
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
