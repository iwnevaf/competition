# 連想配列

[Library Checker: Associative Array](https://judge.yosupo.jp/problem/associative_array)（問題 ID `associative_array`）

使うモジュール: [コレクションの共通操作](../modules/collection/README.md)

## 問題の要約

整数のキーに整数の値を対応させる配列を持つ。どのキーの値も、初めは $0$ とする。次の $Q$ 個のクエリを順に処理する。

- `0 k v`: キー $k$ の値を $v$ にする。
- `1 k`: キー $k$ の値を出力する。

制約は $1 \le Q \le 10^6$ 、 $0 \le k, v \le 10^{18}$ である。

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

キーの範囲が広いので、登録されたキーだけを持つハッシュ表を使う。代入は `set` で書く。一度も代入していないキーは表にないので、`lookup` が返す `None`・`none` を $0$ に読み替える。各クエリは期待 $O(1)$ で処理できる。

Rust では `type Table = std::collections::BTreeMap<u64, u64>;` に、Nim では `type Assoc = SortedTable[int, int]` に変えるだけで、残りの行を変えずに順序付きの表へ差し替えられる。

## 実装例

### Rust

[`examples/library_checker_associative_array.rs`](../../examples/library_checker_associative_array.rs)

```rust
use competition::{LookupExt, SetExt};
use std::io::{self, Write};

type Table = std::collections::HashMap<u64, u64>;

fn solve(input: &str) -> io::Result<()> {
    let mut tokens = input.split_whitespace();
    let q: usize = tokens.next().unwrap().parse().unwrap();
    let mut a = Table::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let op = tokens.next().unwrap();
        let key = tokens.next().unwrap().parse().unwrap();
        if op == "0" {
            a.set(key, tokens.next().unwrap().parse().unwrap());
        } else {
            writeln!(out, "{}", a.lookup(&key).copied().unwrap_or(0))?;
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?)
}
```

### Nim

[`nim/examples/library_checker_associative_array.nim`](../../nim/examples/library_checker_associative_array.nim)

```nim
import competition
import std/tables

type Assoc = Table[int, int]

proc solve(sc: Scanner) =
  var a: Assoc
  for _ in 0 ..< sc.nextInt:
    let (kind, key) = (sc.nextInt, sc.nextInt)
    if kind == 0: a.set(key, sc.nextInt)
    else: stdout.writeLine a.lookup(key).get(0)

solve(initScanner(stdin.readAll))
```
