use competition::Graph;
use std::collections::VecDeque;

/// n (>= 1)、m、1 始まりの無向辺 m 本を読み、頂点 1 からの距離を返す。
/// 到達できない頂点の距離は -1 とする。
fn solve(input: &str) -> Vec<i64> {
    let mut tokens = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let edges = (0..m).map(|_| (tokens.next().unwrap() - 1, tokens.next().unwrap() - 1));
    let graph = Graph::undirected(n, edges);

    let mut dist = vec![-1; n];
    dist[0] = 0;
    let mut queue = VecDeque::from([0]);
    while let Some(u) = queue.pop_front() {
        for v in graph.neighbors(u) {
            if dist[v] == -1 {
                dist[v] = dist[u] + 1;
                queue.push_back(v);
            }
        }
    }
    dist
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    for d in solve(&input) {
        println!("{d}");
    }
}

#[test]
fn distances_include_source_and_unreachable_vertices() {
    assert_eq!(solve("1 0"), [0]);
    assert_eq!(
        solve("6 5\n2 1\n2 3\n2 3\n3 3\n6 3\n"),
        [0, 1, 2, -1, -1, 3]
    );
}

#[test]
fn finds_the_shorter_of_two_paths() {
    assert_eq!(solve("5 5\n1 2\n1 3\n3 4\n4 5\n2 5\n"), [0, 1, 1, 2, 2]);
}
