use super::*;

#[test]
fn heap_pushes_are_bounded() {
    let n = 200_000;
    let m = 500_000;
    let g = Graph::directed(
        n,
        (0..m - n + 2)
            .map(|i| (0, 1, (m - i) as u64))
            .chain((1..n - 1).map(|v| (v - 1, v, 1u64))),
    );
    for goal in [None, Some(1), Some(n - 2), Some(n - 1)] {
        let (d, pushes) = search(&g, [0, 0], goal, |_| {}, |_, _, _| {});
        assert!(pushes <= n + m);
        if goal.is_none() {
            assert_eq!(pushes, m + 1);
        }
        let t = goal.unwrap_or(n - 2);
        assert_eq!(d[t], (t < n - 1).then_some(t as u64));
    }
}
