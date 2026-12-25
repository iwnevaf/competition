use super::Submission;
use std::fmt::Write;
use std::time::Duration;

const N: usize = 500_000;
const LIMIT: Duration = Duration::from_secs(if cfg!(debug_assertions) { 15 } else { 5 });

#[test]
fn segment_tree_range_min() {
    let id = "segment_tree_range_min";
    let s = Submission::compile(id, &["scanner", "segment_tree"]);
    s.samples(id, |_, _| {});

    let mut state = 0x1234_5678_9abc_def1_u64;
    let mut next = |bound: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize % bound
    };
    for n in (1..=20).cycle().take(40) {
        let mut a: Vec<i64> = (0..n).map(|_| next(21) as i64 - 10).collect();
        let mut input = format!("{n} 50\n");
        for v in &a {
            write!(input, "{v} ").unwrap();
        }
        input.push('\n');
        let mut expected = Vec::new();
        for _ in 0..50 {
            let (kind, p, x) = (next(4), next(n), next(21) as i64 - 10);
            match kind {
                0 => {
                    writeln!(input, "0 {p} {x}").unwrap();
                    a[p] = a[p].min(x);
                }
                1 => {
                    writeln!(input, "1 {p} {x}").unwrap();
                    a[p] = x;
                }
                2 => {
                    let r = p + 1 + next(n - p);
                    writeln!(input, "2 {p} {r}").unwrap();
                    expected.push(*a[p..r].iter().min().unwrap());
                }
                _ => {
                    writeln!(input, "3 {p}").unwrap();
                    expected.push(a[p]);
                }
            }
        }
        let actual: Vec<i64> = s
            .run(&input, Duration::from_secs(2))
            .split_whitespace()
            .map(|t| t.parse().unwrap())
            .collect();
        assert_eq!(actual, expected, "input={input}");
    }

    // 値が i の列で、区間の最小値は左端の値。
    let mut input = format!("{N} {N}\n");
    for i in 0..N {
        write!(input, "{i} ").unwrap();
    }
    input.push('\n');
    let mut expected = String::new();
    for i in 0..N / 2 {
        writeln!(input, "0 {i} -1\n2 {i} {N}").unwrap();
        writeln!(expected, "-1").unwrap();
    }
    assert!(
        s.run(&input, LIMIT)
            .split_whitespace()
            .eq(expected.split_whitespace())
    );
}
