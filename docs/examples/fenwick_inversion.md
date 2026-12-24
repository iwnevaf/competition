# 転倒数

自作の例題（問題 ID `fenwick_inversion`）

使うモジュール: [`FenwickTree`](../modules/fenwick-tree/README.md)、[座標圧縮](../modules/coordinate-compression/README.md)

## 問題文

長さ $N$ の整数列 $a_0, \dots, a_{N-1}$ がある。 $i < j$ かつ $a_i > a_j$ となる組 $(i, j)$ の個数を求める。

### 入力

```text
N
a_0 a_1 … a_{N-1}
```

$N = 0$ のとき、値の行はないか、空行になる。

### 出力

個数を 1 行に出力する。

### 制約

- $0 \le N \le 5 \times 10^5$
- $\lvert a_i \rvert \le 10^9$
- 実行時間は 1 ケース 5 秒以内

## 考え方

左から順に見て、 $a_j$ より前にある、 $a_j$ より大きい値の個数を足し合わせる。

値を座標圧縮で順位 $0, 1, \dots$ に直し、「順位 $x$ の値が何回現れたか」を Fenwick 木で持つ。 $j$ 番目の値の順位を $x$ とすると、それまでの $j$ 個のうち順位が $x$ 以下のものは `prefix_fold(x + 1)` 個なので、残りの $j - {}$ `prefix_fold(x + 1)` 個が大きい値になる。全体で $O(N \log N)$ 。

答えは最大 $N(N-1)/2$ で、64 ビット整数に収まる。`prefix_fold` は逆元を必要としないので、符号なし整数の和でも使える。

## 実装例

### Rust

[`examples/fenwick_inversion.rs`](../../examples/fenwick_inversion.rs)

```rust
use competition::{AddAtExt, Additive, FenwickTree, compress};

fn solve(input: &str) -> usize {
    let mut tokens = input
        .split_ascii_whitespace()
        .map(|t| t.parse::<i64>().unwrap());
    let n = tokens.next().unwrap() as usize;
    let (ranks, comp) = compress(tokens.take(n));
    let mut seen = FenwickTree::with_len(comp.len(), Additive::<usize>::new());
    let mut answer = 0;
    for (i, &x) in ranks.iter().enumerate() {
        answer += i - seen.prefix_fold(x + 1);
        seen.add_at(x, 1);
    }
    answer
}

fn main() -> std::io::Result<()> {
    println!("{}", solve(&std::io::read_to_string(std::io::stdin())?));
    Ok(())
}
```

### Nim

[`nim/examples/fenwick_inversion.nim`](../../nim/examples/fenwick_inversion.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (ranks, cc) = sc.ints(sc.nextInt).compress
  var seen = initFenwickTree(cc.len, Additive[int]())
  var answer = 0
  for i, x in ranks:
    answer += i - seen.prefixFold(x + 1)
    seen.addAt(x, 1)
  echo answer

solve(initScanner(stdin.readAll))
```

## サンプル

### `all_equal`

同じ値は数えない。

入力

[`tests/problems/fenwick_inversion/all_equal.in`](../../tests/problems/fenwick_inversion/all_equal.in)

```text
3
2 2 2
```

出力

[`tests/problems/fenwick_inversion/all_equal.out`](../../tests/problems/fenwick_inversion/all_equal.out)

```text
0
```

### `duplicates`

重複する値。

入力

[`tests/problems/fenwick_inversion/duplicates.in`](../../tests/problems/fenwick_inversion/duplicates.in)

```text
5
3 1 4 1 5
```

出力

[`tests/problems/fenwick_inversion/duplicates.out`](../../tests/problems/fenwick_inversion/duplicates.out)

```text
3
```

### `empty`

空の列。

入力

[`tests/problems/fenwick_inversion/empty.in`](../../tests/problems/fenwick_inversion/empty.in)

```text
0

```

出力

[`tests/problems/fenwick_inversion/empty.out`](../../tests/problems/fenwick_inversion/empty.out)

```text
0
```

### `negative`

負の値と、値の範囲の端。

入力

[`tests/problems/fenwick_inversion/negative.in`](../../tests/problems/fenwick_inversion/negative.in)

```text
3
-1000000000 1000000000 -1000000000
```

出力

[`tests/problems/fenwick_inversion/negative.out`](../../tests/problems/fenwick_inversion/negative.out)

```text
1
```

### `reversed`

降順の列。

入力

[`tests/problems/fenwick_inversion/reversed.in`](../../tests/problems/fenwick_inversion/reversed.in)

```text
4
4 3 2 1
```

出力

[`tests/problems/fenwick_inversion/reversed.out`](../../tests/problems/fenwick_inversion/reversed.out)

```text
6
```

### `single`

1 要素の列。

入力

[`tests/problems/fenwick_inversion/single.in`](../../tests/problems/fenwick_inversion/single.in)

```text
1
7
```

出力

[`tests/problems/fenwick_inversion/single.out`](../../tests/problems/fenwick_inversion/single.out)

```text
0
```

### `sorted`

昇順の列。

入力

[`tests/problems/fenwick_inversion/sorted.in`](../../tests/problems/fenwick_inversion/sorted.in)

```text
4
1 2 3 4
```

出力

[`tests/problems/fenwick_inversion/sorted.out`](../../tests/problems/fenwick_inversion/sorted.out)

```text
0
```
