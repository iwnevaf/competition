# 昇順かどうかの判定

自作の例題（問題 ID `yes_no_sorted`）

使うモジュール: [出力の定型](../modules/output-templates/README.md)、[遅延イテレータ（Nim）](../modules/lazy-iterator/README.md)

## 問題文

$N$ 個の整数 $a_1, \dots, a_N$ が、昇順に並んでいるか判定せよ。つまり、 $a_1 \le a_2 \le \dots \le a_N$ が成り立つか答えよ。

### 入力

```text
N
a_1 … a_N
```

### 出力

昇順に並んでいるなら `Yes`、そうでなければ `No` を出力する。

### 制約

- $1 \le N \le 2 \times 10^5$
- $-10^9 \le a_i \le 10^9$

## 考え方

隣り合う 2 つの要素がすべて $a_i \le a_{i+1}$ となるかを、`windows(2)` と `all` で調べる。得られた真偽値を `yes_no` で文字列にする。時間は $O(N)$ 。

## 実装例

### Rust

[`examples/yes_no_sorted.rs`](../../examples/yes_no_sorted.rs)

```rust
use competition::{DisplayLine, YesNo};

/// 数列が昇順に並んでいるかを `Yes` / `No` で答える。
fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let a: Vec<i64> = tokens.take(n).map(|t| t.parse().unwrap()).collect();
    a.windows(2).all(|w| w[0] <= w[1]).yes_no().println();
}
```

### Nim

[`nim/examples/yes_no_sorted.nim`](../../nim/examples/yes_no_sorted.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let a = sc.ints(sc.nextInt)
  echo a.windows(2).all(w => w[0] <= w[1]).yesNo

solve(initScanner(stdin.readAll))
```

## サンプル

### `all_equal`

すべて同値。

入力

[`tests/problems/yes_no_sorted/all_equal.in`](../../tests/problems/yes_no_sorted/all_equal.in)

```text
4
3 3 3 3
```

出力

[`tests/problems/yes_no_sorted/all_equal.out`](../../tests/problems/yes_no_sorted/all_equal.out)

```text
Yes
```

### `descending`

降順。

入力

[`tests/problems/yes_no_sorted/descending.in`](../../tests/problems/yes_no_sorted/descending.in)

```text
3
3 2 1
```

出力

[`tests/problems/yes_no_sorted/descending.out`](../../tests/problems/yes_no_sorted/descending.out)

```text
No
```

### `negative`

負の値。

入力

[`tests/problems/yes_no_sorted/negative.in`](../../tests/problems/yes_no_sorted/negative.in)

```text
3
-5 -5 0
```

出力

[`tests/problems/yes_no_sorted/negative.out`](../../tests/problems/yes_no_sorted/negative.out)

```text
Yes
```

### `single`

要素 1 個。

入力

[`tests/problems/yes_no_sorted/single.in`](../../tests/problems/yes_no_sorted/single.in)

```text
1
5
```

出力

[`tests/problems/yes_no_sorted/single.out`](../../tests/problems/yes_no_sorted/single.out)

```text
Yes
```

### `sorted`

同値を含む昇順。

入力

[`tests/problems/yes_no_sorted/sorted.in`](../../tests/problems/yes_no_sorted/sorted.in)

```text
3
1 2 2
```

出力

[`tests/problems/yes_no_sorted/sorted.out`](../../tests/problems/yes_no_sorted/sorted.out)

```text
Yes
```

### `unsorted`

昇順でない。

入力

[`tests/problems/yes_no_sorted/unsorted.in`](../../tests/problems/yes_no_sorted/unsorted.in)

```text
3
1 3 2
```

出力

[`tests/problems/yes_no_sorted/unsorted.out`](../../tests/problems/yes_no_sorted/unsorted.out)

```text
No
```
