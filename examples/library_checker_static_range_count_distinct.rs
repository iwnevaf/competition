use competition::CountTableExt;
use std::io::{self, Write};

/// Mo のアルゴリズムで、半開区間 `[l, r)` に現れる異なる値の個数を答える。
fn solve(a: &[u32], queries: &[(usize, usize)]) -> Vec<usize> {
    // 値を昇順の順位に直し、窓の回数を配列で持つ。
    let keys: Vec<u32> = a
        .iter()
        .copied()
        .count_table()
        .into_iter()
        .map(|(key, _)| key)
        .collect();
    let ranks: Vec<usize> = a.iter().map(|x| keys.binary_search(x).unwrap()).collect();

    let block = (a.len() as f64 / (queries.len().max(1) as f64).sqrt()).max(1.0) as usize;
    let mut order: Vec<usize> = (0..queries.len()).collect();
    order.sort_unstable_by_key(|&i| {
        let (l, r) = queries[i];
        let block_index = l / block;
        (
            block_index,
            if block_index.is_multiple_of(2) { r } else { !r },
        )
    });

    let mut window = vec![0_usize; keys.len()];
    let mut distinct = 0;
    let (mut left, mut right) = (0, 0);
    let mut answers = vec![0; queries.len()];
    for i in order {
        let (l, r) = queries[i];
        while left > l {
            left -= 1;
            distinct += usize::from(window[ranks[left]] == 0);
            window[ranks[left]] += 1;
        }
        while right < r {
            distinct += usize::from(window[ranks[right]] == 0);
            window[ranks[right]] += 1;
            right += 1;
        }
        while left < l {
            window[ranks[left]] -= 1;
            distinct -= usize::from(window[ranks[left]] == 0);
            left += 1;
        }
        while right > r {
            right -= 1;
            window[ranks[right]] -= 1;
            distinct -= usize::from(window[ranks[right]] == 0);
        }
        answers[i] = distinct;
    }
    answers
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let a: Vec<u32> = tokens
        .by_ref()
        .take(n)
        .map(|token| token.parse().unwrap())
        .collect();
    let queries: Vec<(usize, usize)> = (0..q)
        .map(|_| {
            let l = tokens.next().unwrap().parse().unwrap();
            let r = tokens.next().unwrap().parse().unwrap();
            (l, r)
        })
        .collect();

    let mut output = io::BufWriter::new(io::stdout().lock());
    for answer in solve(&a, &queries) {
        writeln!(output, "{answer}")?;
    }
    output.flush()
}
