# 数当て

自作の例題（問題 ID `scanner_guess_number`）

使うモジュール: [Scanner](../modules/scanner/README.md)、[二分探索](../modules/binary-search/README.md)

## 問題文

この問題はインタラクティブ形式である。

ジャッジは、 $1$ 以上 $N$ 以下の整数 $x$ を隠し持っている。次の質問を 30 回まで行い、 $x$ を当てよ。

- $1 \le m \le N$ となる整数 $m$ を選び、 $x \ge m$ かどうかを尋ねる。

### 入出力

はじめに、 $N$ が 1 行で与えられる。

質問は、次の形で 1 行に出力する。

```text
? m
```

これに対して、 $x \ge m$ なら `>=`、そうでなければ `<` が 1 行で与えられる。

答えは、次の形で 1 行に出力し、直ちにプログラムを終了する。

```text
! x
```

質問と答えは、出力するたびに送り出す（flush する）必要がある。

### 制約

- $1 \le N \le 10^9$

## 考え方

「 $x \ge m$ か」は、 $m$ が小さいほうから順に真が続き、途中から偽になる。最後に真になる $m$ が $x$ なので、[`last_true`](../modules/binary-search/README.md) の条件の中で質問する。 $1$ から $N$ までの二分探索なので、質問は 30 回以内で終わる。

入力は `Scanner::interactive()`・`interactiveScanner()` で、必要になったときに 1 行ずつ読む。出力には、行ごとに送り出す `println!`・`echo` を使う。

## 実装例

### Rust

[`examples/scanner_guess_number.rs`](../../examples/scanner_guess_number.rs)

```rust
use competition::{Scanner, last_true};

fn solve(sc: &mut Scanner) {
    let n = sc.u32();
    let x = last_true(1..n + 1, |m| {
        println!("? {m}");
        sc.string() == ">="
    })
    .unwrap();
    println!("! {x}");
}

fn main() {
    solve(&mut Scanner::interactive());
}
```

### Nim

[`nim/examples/scanner_guess_number.nim`](../../nim/examples/scanner_guess_number.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let n = sc.nextInt
  proc atLeast(m: int): bool =
    echo "? ", m
    sc.nextString == ">="
  echo "! ", lastTrue(1 .. n, atLeast).get

solve(interactiveScanner())
```

## サンプル

ジャッジとのやり取りの例。 $N = 10$ 、 $x = 3$ のとき、次のように進む。質問の順は上の提出例のもので、選び方は実装によって変わる。

| 入力 | 出力 | 説明 |
|---|---|---|
| `10` | | $N = 10$ |
| | `? 6` | $x \ge 6$ か |
| `<` | | いいえ |
| | `? 3` | $x \ge 3$ か |
| `>=` | | はい |
| | `? 5` | $x \ge 5$ か |
| `<` | | いいえ |
| | `? 4` | $x \ge 4$ か |
| `<` | | いいえ |
| | `! 3` | 答え |

テストでは、次の $N$ と $x$ で確かめる。

| 名前 | `N` | `x` | 確かめる境界 |
|---|---|---|---|
| `one` | 1 | 1 | 範囲が 1 点（提出例は `? 1` を 1 回質問する） |
| `two_low` | 2 | 1 | 小さい範囲の下端 |
| `two_high` | 2 | 2 | 小さい範囲の上端 |
| `small_low` | 10 | 1 | 下端 |
| `small_high` | 10 | 10 | 上端 |
| `large_low` | `10^9` | 1 | 大きい範囲の下端 |
| `large_high` | `10^9` | `10^9` | 大きい範囲の上端、質問回数の上限 |
| `large_power` | `10^9` | `2^29` | 2 のべき |
