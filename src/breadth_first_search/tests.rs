use super::*;

fn check_pushes(n: usize, edges: &[(usize, usize, u8)]) {
    for graph in [Graph::directed(n, edges), Graph::undirected(n, edges)] {
        for target in [None, Some(n - 1)] {
            for weighted in [false, true] {
                let mut settled = 0;
                let (_, pushes) = search(
                    &graph,
                    (0..n).step_by(1000),
                    target,
                    |&w| !weighted || w == 1,
                    |_, _, _| {},
                    |_| settled += 1,
                );
                assert!(pushes >= settled);
                assert!(pushes <= if weighted { 2 * n } else { n }, "{pushes}");
            }
        }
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
    let mut order = Vec::new();
    let (dist, pushes) = search(
        &graph,
        [0, 0],
        None,
        costs_one,
        |_, _, _| {},
        |u| order.push(u),
    );
    assert_eq!(pushes, 2 * n - 1);
    assert_eq!(order.len(), n);
    assert_eq!(dist, vec![Some(0); n]);
}

#[test]
fn goal_stops_before_scanning_outgoing_edges() {
    let g = Graph::directed(3, [(0, 1), (1, 2)]);
    let (dist, pushes) = search(&g, [0], Some(1), |_| true, |_, _, _| {}, |_| {});
    assert_eq!(dist, [Some(0), Some(1), None]);
    assert_eq!(pushes, 2);
}
