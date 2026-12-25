# 多数の A + B

[Library Checker: Many A + B](https://judge.yosupo.jp/problem/many_aplusb)（問題 ID `many_aplusb`）

使うモジュール: [Scanner](../modules/scanner/README.md)

## 問題の要約

$T$ 組の整数 $A, B$ が与えられる。それぞれについて $A + B$ を求める。

- $1 \le T \le 10^6$
- $0 \le A, B \le 10^{18}$

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

入出力の速さを確かめる問題である。入力は全体を読み切ってから `Scanner` に渡す。出力は 1 行ごとに送り出すと遅いので、Rust では `BufWriter` に、Nim では `stdout.writeLine` で書く。

## 実装例

### Rust

[`examples/library_checker_many_aplusb.rs`](../../examples/library_checker_many_aplusb.rs)

```rust
use competition::Scanner;
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..sc.usize() {
        writeln!(out, "{}", sc.u64() + sc.u64())?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
```

### Nim

[`nim/examples/library_checker_many_aplusb.nim`](../../nim/examples/library_checker_many_aplusb.nim)

```nim
import competition

proc solve(sc: Scanner) =
  for _ in 0 ..< sc.nextInt: stdout.writeLine sc.nextInt + sc.nextInt

solve(initScanner(stdin.readAll))
```
