# 在庫数の上書き

自作の例題（問題 ID `set_counts`）

使うモジュール: [カウントテーブル](../modules/count-table/README.md)、[コレクションの共通操作](../modules/collection/README.md)

## 問題文

どの商品も、初めは在庫が $0$ 個である。次の $Q$ 個の更新を順に処理し、そのたびに、在庫の総数と、在庫が 1 個以上ある商品の種類数を求める。

- 商品 $k$ の在庫を $v$ 個にする。

### 入力

```text
Q
k_1 v_1
⋮
k_Q v_Q
```

### 出力

$Q$ 行に、更新の後の総数と種類数を空白区切りで出力する。

### 制約

- $1 \le Q \le 2 \times 10^5$
- $0 \le k \le 10^9$
- $0 \le v \le 10^4$

## 考え方

商品番号ごとの在庫数を回数表で持つ。回数表の `set` は回数を置き換え、 $0$ を指定するとキーを消す。総数と種類数は回数表が管理しているので、`total` と `distinct` で $O(1)$ で読める。更新は $O(\log Q)$ 。

## 実装例

### Rust

[`examples/set_counts.rs`](../../examples/set_counts.rs)

```rust
use competition::{CountTable, SetExt};
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let mut counts = CountTable::<usize>::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let k = tokens.next().unwrap().parse().unwrap();
        let v = tokens.next().unwrap().parse().unwrap();
        counts.set(k, v);
        writeln!(out, "{} {}", counts.total(), counts.distinct())?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
```

### Nim

[`nim/examples/set_counts.nim`](../../nim/examples/set_counts.nim)

```nim
import competition

proc solve(sc: Scanner) =
  var counts: SortedCountTable[int]
  for _ in 0 ..< sc.nextInt:
    let (k, v) = (sc.nextInt, sc.nextInt)
    counts.set(k, v)
    stdout.writeLine counts.total, " ", counts.distinct

solve(initScanner(stdin.readAll))
```

## サンプル

### `overwrite`

疎な商品番号、減少、同じ値、増加、0 個への更新。

入力

[`tests/problems/set_counts/overwrite.in`](../../tests/problems/set_counts/overwrite.in)

```text
6
2 3
1000000000 4
2 1
2 1
2 5
1000000000 0
```

出力

[`tests/problems/set_counts/overwrite.out`](../../tests/problems/set_counts/overwrite.out)

```text
3 1
7 2
5 2
5 2
9 2
5 1
```

### `zero`

在庫のない商品を 0 個にする更新と、最後の商品がなくなる場合。

入力

[`tests/problems/set_counts/zero.in`](../../tests/problems/set_counts/zero.in)

```text
3
0 0
0 8
0 0
```

出力

[`tests/problems/set_counts/zero.out`](../../tests/problems/set_counts/zero.out)

```text
0 0
8 1
0 0
```
