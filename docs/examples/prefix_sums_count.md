# 文字の出現回数

自作の例題（問題 ID `prefix_sums_count`）

使うモジュール: [累積和](../modules/prefix-sums/README.md)、[遅延イテレータ](../modules/lazy-iterator/README.md)（Nim）

## 問題文

英小文字からなる長さ $N$ の文字列 $S$ がある。 $Q$ 個の区間 $[l, r)$ について、 $S_l, \dots, S_{r-1}$ に含まれる `a` の個数を求める。

### 入力

```text
N Q
S
l_1 r_1
⋮
l_Q r_Q
```

### 出力

$Q$ 行に、個数を 1 つずつ出力する。

### 制約

- $1 \le N, Q \le 5 \times 10^5$
- $0 \le l \le r \le N$
- 実行時間は 1 ケース 5 秒以内

## 考え方

`a` の位置を $1$ 、他の位置を $0$ とした列を考えると、答えは区間の和になる。列は更新されないので、`PrefixSums` で各区間に $O(1)$ で答える。

## 実装例

### Rust

[`examples/prefix_sums_count.rs`](../../examples/prefix_sums_count.rs)

```rust
use competition::PrefixSums;
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let _n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let s = tokens.next().unwrap();
    let counts = PrefixSums::from_unsigned(s.bytes().map(|b| usize::from(b == b'a')));
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let l: usize = tokens.next().unwrap().parse().unwrap();
        let r: usize = tokens.next().unwrap().parse().unwrap();
        writeln!(out, "{}", counts.fold(l..r))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
```

### Nim

[`nim/examples/prefix_sums_count.nim`](../../nim/examples/prefix_sums_count.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (_, q) = (sc.nextInt, sc.nextInt)
  let counts = initPrefixSums(sc.nextString.iter.map(c => ord(c == 'a')), Additive[int]())
  for _ in 0 ..< q:
    let (l, r) = (sc.nextInt, sc.nextInt)
    stdout.writeLine counts.fold(l ..< r)

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

全体・端・空の区間。

入力

[`tests/problems/prefix_sums_count/basic.in`](../../tests/problems/prefix_sums_count/basic.in)

```text
5 6
abaca
0 5
1 2
0 1
4 5
3 3
1 4
```

出力

[`tests/problems/prefix_sums_count/basic.out`](../../tests/problems/prefix_sums_count/basic.out)

```text
3
0
1
1
0
1
```

### `all`

すべて `a` の文字列。

入力

[`tests/problems/prefix_sums_count/all.in`](../../tests/problems/prefix_sums_count/all.in)

```text
4 3
aaaa
0 4
1 3
2 2
```

出力

[`tests/problems/prefix_sums_count/all.out`](../../tests/problems/prefix_sums_count/all.out)

```text
4
2
0
```

### `none`

`a` を含まない文字列と、 $N = 1$。

入力

[`tests/problems/prefix_sums_count/none.in`](../../tests/problems/prefix_sums_count/none.in)

```text
1 3
b
0 1
0 0
1 1
```

出力

[`tests/problems/prefix_sums_count/none.out`](../../tests/problems/prefix_sums_count/none.out)

```text
0
0
0
```
