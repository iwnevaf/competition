# 静的な区間和

[Library Checker: Static Range Sum](https://judge.yosupo.jp/problem/static_range_sum)（問題 ID `static_range_sum`）

使うモジュール: [累積和](../modules/prefix-sums/README.md)

## 問題の要約

長さ $N$ の整数列 $a_0, \dots, a_{N-1}$ と、 $Q$ 個の区間 $[l, r)$ が与えられる。それぞれの区間の和 $a_l + a_{l+1} + \dots + a_{r-1}$ を求める。

制約は $N, Q \le 5 \times 10^5$ 、 $0 \le a_i \le 10^9$ である。

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

先頭 $k$ 個の和を $s_k$ とすると、区間の和は $s_r - s_l$ になる。 $s$ を先に $O(N)$ で求めておけば、各区間に $O(1)$ で答えられる。和は最大 $5 \times 10^{14}$ なので、`i64`・`int` に収まる。

## 解法 1: 累積和の列

`prefix_sums` が返す列から、差を自分で求める。

### Rust

[`examples/library_checker_static_range_sum.rs`](../../examples/library_checker_static_range_sum.rs)

```rust
use competition::PrefixSumsExt;
use std::io::{self, Write};

fn solve(input: &str) -> Vec<i64> {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let prefix = tokens
        .by_ref()
        .take(n)
        .map(|token| token.parse::<i64>().unwrap())
        .prefix_sums(0);

    (0..q)
        .map(|_| {
            let l: usize = tokens.next().unwrap().parse().unwrap();
            let r: usize = tokens.next().unwrap().parse().unwrap();
            prefix[r] - prefix[l]
        })
        .collect()
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = io::BufWriter::new(io::stdout().lock());
    for answer in solve(&input) {
        writeln!(output, "{answer}")?;
    }
    output.flush()
}
```

### Nim

[`nim/examples/library_checker_static_range_sum.nim`](../../nim/examples/library_checker_static_range_sum.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  let sums = sc.ints(n).prefixSums
  for _ in 0 ..< q:
    let (l, r) = (sc.nextInt, sc.nextInt)
    stdout.writeLine sums[r] - sums[l]

solve(initScanner(stdin.readAll))
```

## 解法 2: `PrefixSums`

差を書かずに、`fold(l..r)` で区間を指定する。符号なし整数で読んだ列を `from_unsigned` に渡す。

### Rust

[`examples/library_checker_static_range_sum_unsigned.rs`](../../examples/library_checker_static_range_sum_unsigned.rs)

```rust
use competition::PrefixSums;
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let values = tokens.by_ref().take(n).map(|t| t.parse::<u64>().unwrap());
    let a = PrefixSums::from_unsigned(values);
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let l: usize = tokens.next().unwrap().parse().unwrap();
        let r: usize = tokens.next().unwrap().parse().unwrap();
        writeln!(out, "{}", a.fold(l..r))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
```

### Nim

Nim には `from_unsigned` に当たる操作がない。`initPrefixSums(sc.ints(n), Additive[int]())` で作り、`a.fold(l ..< r)` と書く。提出例のファイルは置いていない。
