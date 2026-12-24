use competition::Graph;
use std::hint::black_box;
use std::time::Instant;

fn compare<T: PartialEq + std::fmt::Debug>(name: &str, dist: impl Fn() -> T, full: impl Fn() -> T) {
    let expected = full();
    let variants: [&dyn Fn() -> T; 2] = [&dist, &full];
    let mut samples = [[0.0; 20]; 2];
    for i in 0..22 {
        for k in [i % 2, 1 - i % 2] {
            let start = Instant::now();
            let output = black_box(variants[k]());
            let elapsed = start.elapsed();
            assert_eq!(output, expected);
            let drop_start = Instant::now();
            drop(output);
            let total = elapsed + drop_start.elapsed();
            if i >= 2 {
                samples[k][i - 2] = total.as_secs_f64() * 1e6;
            }
        }
    }
    let [a, b] = samples.map(|mut s| {
        s.sort_by(f64::total_cmp);
        (s[9] + s[10]) / 2.
    });
    println!("{name}: 距離専用 {a:.2} μs, 構造体 {b:.2} μs");
}

#[test]
#[ignore = "比較計測。docs/modules/dijkstra/internals.md を参照"]
fn compare_distances() {
    let n = 20_000;
    let line: Vec<_> = (1..n).map(|v| (v - 1, v, 1u64)).collect();
    let g = Graph::directed(n + 1, line.iter().copied());
    let mut seed = 42u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize
    };
    let random = Graph::directed(
        n + 1,
        line.into_iter()
            .chain((0..80_001).map(|_| (next() % n, next() % n, (next() % 1000) as u64))),
    );
    for (case, g, t) in [
        ("near", &g, 10),
        ("far", &g, n - 1),
        ("random", &random, n - 1),
        ("unreachable", &random, n),
    ] {
        let g = black_box(g);
        compare(
            &format!("{case}/all"),
            || g.dijkstra_distances([0]),
            || g.dijkstra([0]).dist,
        );
        compare(
            &format!("{case}/goal"),
            || g.dijkstra_distance([0], t),
            || g.dijkstra_to([0], t).map(|r| r.dist),
        );
    }
}
