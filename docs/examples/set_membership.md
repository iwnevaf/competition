# 出席人数

自作の例題（問題 ID `set_membership`）

使うモジュール: [コレクションの共通操作](../modules/collection/README.md)

## 問題文

番号 $0, \dots, N - 1$ の $N$ 人がいて、初めは全員が欠席している。次の $Q$ 個の指示を順に処理し、そのたびに出席している人数を求める。

- $b = 1$ なら人 $i$ を出席にし、 $b = 0$ なら欠席にする。すでにその状態なら何も変わらない。

### 入力

```text
N Q
i_1 b_1
⋮
i_Q b_Q
```

### 出力

$Q$ 行に、指示の後の出席人数を 1 つずつ出力する。

### 制約

- $1 \le N, Q \le 2 \times 10^5$
- $0 \le i < N$
- $b$ は $0$ か $1$

## 考え方

出席している人の番号の集合を持つ。`set(i, b)` は、 $b$ が真なら要素を加え、偽なら取り除くので、場合分けが要らない。出席人数は集合の大きさ `len` になる。各指示は期待 $O(1)$ で処理できる。

`Vec<bool>` に替えると `set` は同じように書けるが、`len` は全員の人数になる。

## 実装例

### Rust

[`examples/set_membership.rs`](../../examples/set_membership.rs)

```rust
use competition::SetExt;
use std::collections::HashSet;
use std::io::{self, Write};

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let _n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let mut seen = HashSet::<usize>::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let i = tokens.next().unwrap().parse().unwrap();
        seen.set(i, tokens.next().unwrap() == "1");
        writeln!(out, "{}", seen.len())?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
```

### Nim

[`nim/examples/set_membership.nim`](../../nim/examples/set_membership.nim)

```nim
import competition
import std/sets

proc solve(sc: Scanner) =
  let (_, q) = (sc.nextInt, sc.nextInt)
  var seen: HashSet[int]
  for _ in 0 ..< q:
    let (i, present) = (sc.nextInt, sc.nextInt == 1)
    seen.set(i, present)
    stdout.writeLine seen.len

solve(initScanner(stdin.readAll))
```

## サンプル

### `ends`

両端の番号、他の人の状態の保持、再び出席にする場合。

入力

[`tests/problems/set_membership/ends.in`](../../tests/problems/set_membership/ends.in)

```text
4 4
3 1
0 1
3 0
3 1
```

出力

[`tests/problems/set_membership/ends.out`](../../tests/problems/set_membership/ends.out)

```text
1
2
1
2
```

### `repeat`

欠席者を欠席に、出席者を出席にする指示。

入力

[`tests/problems/set_membership/repeat.in`](../../tests/problems/set_membership/repeat.in)

```text
1 5
0 0
0 1
0 1
0 0
0 0
```

出力

[`tests/problems/set_membership/repeat.out`](../../tests/problems/set_membership/repeat.out)

```text
0
1
1
0
0
```
