use super::*;

#[test]
fn each_adjacency_entry_is_scanned_once() {
    const N: usize = 500_000;
    let handle = 250_000;
    let edges = (1..=N).map(|v| ((v - 1).min(handle), v));
    let broom = Graph::undirected(N + 1, edges);
    let (tree, count) = traverse(&broom, [0]);
    assert_eq!(tree.depth[N], Some(handle + 1));
    assert_eq!(count, 2 * N);
    let mut seed = 0x63a2_7889_c61f_7295u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % N
    };
    let edges: Vec<_> = (0..N).map(|_| (next(), next())).collect();
    assert_eq!(traverse(&Graph::directed(N, &edges), 0..N).1, N);
    assert_eq!(traverse(&Graph::undirected(N, &edges), 0..N).1, 2 * N);
}
