use competition::Graph;

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let s = tokens.next().unwrap();
    let t = tokens.next().unwrap();
    let edges = (0..m).map(|_| {
        (
            tokens.next().unwrap(),
            tokens.next().unwrap(),
            u8::try_from(tokens.next().unwrap()).unwrap(),
        )
    });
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
    println!("{}", solve(&input));
}
