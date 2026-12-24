# 増加部分列の重みの最大値

自作の例題（問題 ID `fenwick_max_increasing_sum`）

使うモジュール: [`FenwickTree`](../modules/fenwick-tree/README.md)、[座標圧縮](../modules/coordinate-compression/README.md)

## 問題文

$N$ 個の要素が並んでいて、 $i$ 番目の要素は高さ $h_i$ と重み $w_i$ を持つ。高さが狭義単調増加になるように部分列を選ぶとき、重みの和の最大値を求める。何も選ばなくてもよい。

### 入力

```text
N
h_0 h_1 … h_{N-1}
w_0 w_1 … w_{N-1}
```

$N = 0$ のとき、値の行はないか、空行になる。

### 出力

最大値を 1 行に出力する。

### 制約

- $0 \le N \le 5 \times 10^5$
- $\lvert h_i \rvert \le 10^9$
- $1 \le w_i \le 10^9$
- 実行時間は 1 ケース 5 秒以内

## 考え方

高さを座標圧縮で順位に直し、「最後に選んだ要素の順位が $x$ のときの、重みの和の最大値」を $dp_x$ とする。左から順に、順位 $x$ ・重み $w$ の要素について次のように更新する。

$$
dp_x \leftarrow \max(dp_x, \; \max(0, dp_0, \dots, dp_{x-1}) + w)
$$

必要なのは先頭からの区間の最大値と、値を大きくする更新だけなので、逆元のない `Max` の Fenwick 木で足りる。全体で $O(N \log N)$ 。

木の初期値は型の最小値なので、何も選ばない場合の $0$ と `max` をとってから足す。

## 実装例

### Rust

[`examples/fenwick_max_increasing_sum.rs`](../../examples/fenwick_max_increasing_sum.rs)

```rust
use competition::{ChmaxAtExt, FenwickTree, Max, compress};

fn solve(input: &str) -> i64 {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<i64>().unwrap());
    let n = tokens.next().unwrap() as usize;
    let (ranks, comp) = compress(tokens.by_ref().take(n));
    let mut best = FenwickTree::with_len(comp.len(), Max::<i64>::new());
    for (&x, w) in ranks.iter().zip(tokens) {
        let sum = best.prefix_fold(x).max(0) + w;
        best.chmax_at(x, sum);
    }
    best.prefix_fold(comp.len()).max(0)
}

fn main() -> std::io::Result<()> {
    println!("{}", solve(&std::io::read_to_string(std::io::stdin())?));
    Ok(())
}
```

### Nim

[`nim/examples/fenwick_max_increasing_sum.nim`](../../nim/examples/fenwick_max_increasing_sum.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let n = sc.nextInt
  let (ranks, cc) = sc.ints(n).compress
  let weights = sc.ints(n)
  var best = initFenwickTree(cc.len, Max[int]())
  for (x, w) in ranks.iter.zip(weights):
    best.chmaxAt(x, max(best.prefixFold(x), 0) + w)
  echo max(best.prefixFold(cc.len), 0)

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

同じ長さの部分列のうち、重い方を選ぶ。

入力

[`tests/problems/fenwick_max_increasing_sum/basic.in`](../../tests/problems/fenwick_max_increasing_sum/basic.in)

```text
4
1 3 2 4
10 20 30 5
```

出力

[`tests/problems/fenwick_max_increasing_sum/basic.out`](../../tests/problems/fenwick_max_increasing_sum/basic.out)

```text
45
```

### `decreasing`

1 要素だけを選ぶ。

入力

[`tests/problems/fenwick_max_increasing_sum/decreasing.in`](../../tests/problems/fenwick_max_increasing_sum/decreasing.in)

```text
3
3 2 1
1 2 3
```

出力

[`tests/problems/fenwick_max_increasing_sum/decreasing.out`](../../tests/problems/fenwick_max_increasing_sum/decreasing.out)

```text
3
```

### `empty`

$N = 0$。

入力

[`tests/problems/fenwick_max_increasing_sum/empty.in`](../../tests/problems/fenwick_max_increasing_sum/empty.in)

```text
0


```

出力

[`tests/problems/fenwick_max_increasing_sum/empty.out`](../../tests/problems/fenwick_max_increasing_sum/empty.out)

```text
0
```

### `equal`

同じ高さは続けて選べない。

入力

[`tests/problems/fenwick_max_increasing_sum/equal.in`](../../tests/problems/fenwick_max_increasing_sum/equal.in)

```text
3
5 5 5
3 7 2
```

出力

[`tests/problems/fenwick_max_increasing_sum/equal.out`](../../tests/problems/fenwick_max_increasing_sum/equal.out)

```text
7
```

### `large`

32 ビット整数に収まらない和。

入力

[`tests/problems/fenwick_max_increasing_sum/large.in`](../../tests/problems/fenwick_max_increasing_sum/large.in)

```text
3
1 2 3
1000000000 1000000000 1000000000
```

出力

[`tests/problems/fenwick_max_increasing_sum/large.out`](../../tests/problems/fenwick_max_increasing_sum/large.out)

```text
3000000000
```

### `negative_height`

負の高さ。

入力

[`tests/problems/fenwick_max_increasing_sum/negative_height.in`](../../tests/problems/fenwick_max_increasing_sum/negative_height.in)

```text
3
10 -10 0
5 4 4
```

出力

[`tests/problems/fenwick_max_increasing_sum/negative_height.out`](../../tests/problems/fenwick_max_increasing_sum/negative_height.out)

```text
8
```
