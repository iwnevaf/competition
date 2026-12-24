# 区間に現れる値の種類数

[Library Checker: Static Range Count Distinct](https://judge.yosupo.jp/problem/static_range_count_distinct)（問題 ID `static_range_count_distinct`）

使うモジュール: [座標圧縮](../modules/coordinate-compression/README.md)、[カウントテーブル](../modules/count-table/README.md)

## 問題の要約

長さ $N$ の整数列 $A$ と、 $Q$ 個の区間 $[l, r)$ が与えられる。それぞれの区間について、 $A_l, \dots, A_{r-1}$ に現れる異なる値の個数を求める。

制約は $0 \le N, Q \le 5 \times 10^5$ 、 $0 \le A_i \le 10^9$ である。

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

Mo のアルゴリズムを使う。窓 $[\mathrm{left}, \mathrm{right})$ の中の各値の回数と、回数が 1 以上の値の個数を持ち、窓の端を 1 つずつ動かして次の区間に合わせる。区間を、 $l$ を幅 $\max(1, \lfloor N / \sqrt{\max(1, Q)} \rfloor)$ のブロックに分けた番号、 $r$ の順に並べると、端の移動は全体で $O(N \sqrt Q)$ 回になる。 $r$ の向きはブロックごとに反転し、戻る移動を減らす。

$A_i$ は最大 $10^9$ なので、そのままでは回数を配列で持てない。値を昇順の順位に直し、窓の回数を順位の個数の長さの配列で持つ。

## 解法 1: 座標圧縮

`compress` の返す順位の列を、そのまま窓の配列の添字に使う。

### Rust

[`examples/library_checker_static_range_count_distinct.rs`](../../examples/library_checker_static_range_count_distinct.rs)

```rust
use competition::compress;
use std::io::{self, Write};

/// Mo のアルゴリズムで、半開区間 `[l, r)` に現れる異なる値の個数を答える。
fn solve(a: &[u32], queries: &[(usize, usize)]) -> Vec<usize> {
    // 値を昇順の順位に直し、窓の回数を配列で持つ。
    let (ranks, table) = compress(a.iter().copied());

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

    let mut window = vec![0_usize; table.len()];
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
```

### Nim

[`nim/examples/library_checker_static_range_count_distinct.nim`](../../nim/examples/library_checker_static_range_count_distinct.nim)

```nim
import competition
import std/[algorithm, math]

proc countDistinct(a: seq[int]; queries: seq[(int, int)]): seq[int] =
  let (ranks, table) = a.compress
  let width = max(1, int(a.len.float / sqrt(max(1, queries.len).float)))
  let order = queries.iter.enumerate.map((i, (l, r)) => (l div width, if l div width mod 2 == 0: r else: -r, i)).collect.sorted
  var window = newSeq[int](table.len)
  var distinctCount, left, right = 0
  template add(i: int) =
    distinctCount += ord(window[ranks[i]] == 0)
    inc window[ranks[i]]
  template remove(i: int) =
    dec window[ranks[i]]
    distinctCount -= ord(window[ranks[i]] == 0)
  result = newSeq[int](queries.len)
  for (_, _, i) in order:
    let (l, r) = queries[i]
    while left > l:
      dec left
      add(left)
    while right < r:
      add(right)
      inc right
    while left < l:
      remove(left)
      inc left
    while right > r:
      dec right
      remove(right)
    result[i] = distinctCount

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  let a = sc.ints(n)
  let queries = sc.readSeq(q, s => (s.nextInt, s.nextInt))
  for x in countDistinct(a, queries): stdout.writeLine x

solve(initScanner(stdin.readAll))
```

## 解法 2: カウントテーブル

`count_table` の返す表のキー（昇順・重複なし）を順位の表にし、各要素の順位を二分探索で求める。窓そのものを `CountTable` で持つと、数億回の更新がそれぞれ $O(\log d)$ （ $d$ は異なる値の個数）になり、制限時間に収まらないので、窓は配列で持つ。

### Rust

[`examples/library_checker_static_range_count_distinct_count_table.rs`](../../examples/library_checker_static_range_count_distinct_count_table.rs)

```rust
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
```

### Nim

[`nim/examples/library_checker_static_range_count_distinct_count_table.nim`](../../nim/examples/library_checker_static_range_count_distinct_count_table.nim)

```nim
import competition
import std/[algorithm, math]

proc countDistinct(a: seq[int]; queries: seq[(int, int)]): seq[int] =
  let keys = a.countTable.iter.map((key, _) => key).collect
  let ranks = a.iter.map(x => keys.binarySearch(x)).collect
  let width = max(1, int(a.len.float / sqrt(max(1, queries.len).float)))
  let order = queries.iter.enumerate.map((i, (l, r)) => (l div width, if l div width mod 2 == 0: r else: -r, i)).collect.sorted
  var window = newSeq[int](keys.len)
  var distinctCount, left, right = 0
  template add(i: int) =
    distinctCount += ord(window[ranks[i]] == 0)
    inc window[ranks[i]]
  template remove(i: int) =
    dec window[ranks[i]]
    distinctCount -= ord(window[ranks[i]] == 0)
  result = newSeq[int](queries.len)
  for (_, _, i) in order:
    let (l, r) = queries[i]
    while left > l:
      dec left
      add(left)
    while right < r:
      add(right)
      inc right
    while left < l:
      remove(left)
      inc left
    while right > r:
      dec right
      remove(right)
    result[i] = distinctCount

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  let a = sc.ints(n)
  let queries = sc.readSeq(q, s => (s.nextInt, s.nextInt))
  for x in countDistinct(a, queries): stdout.writeLine x

solve(initScanner(stdin.readAll))
```
