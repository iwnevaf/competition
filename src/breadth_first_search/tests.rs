use super::*;

fn check_pushes(n: usize, edges: &[(usize, usize, u8)]) {
    for graph in [Graph::directed(n, edges), Graph::undirected(n, edges)] {
        let (result, pushes) = search(&graph, (0..n).step_by(1000), |&w| w == 1);
        assert!(pushes >= result.order.len());
        assert!(pushes <= 2 * n, "{pushes}");
    }
}

#[test]
fn zero_one_queue_push_bound() {
    let dense: Vec<_> = (0..128)
        .flat_map(|u| (0..128).map(move |v| (u, v, ((u + v) % 2) as u8)))
        .collect();
    check_pushes(128, &dense);

    let mut seed = 0x7726_b752_33ce_f295u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize
    };
    const N: usize = 500_000;
    let edges: Vec<_> = (0..N)
        .map(|_| (next() % N, next() % N, (next() % 2) as u8))
        .collect();
    check_pushes(N, &edges);
}

#[test]
fn every_non_source_can_enter_twice() {
    let n = 128;
    let graph = Graph::directed(n, (1..n).flat_map(|v| [(0, v, 1u8), (0, v, 0)]));
    let (tree, pushes) = search(&graph, [0, 0], |&w| w == 1);
    assert_eq!(pushes, 2 * n - 1);
    assert_eq!(tree.order.len(), n);
    assert_eq!(tree.dist, vec![Some(0); n]);
}
