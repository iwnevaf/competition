# 多数の A + B（128 ビット）

[Library Checker: Many A + B (128 bit)](https://judge.yosupo.jp/problem/many_aplusb_128bit)（問題 ID `many_aplusb_128bit`）

使うモジュール: [Scanner](../modules/scanner/README.md)

## 問題の要約

$T$ 組の整数 $A, B$ が与えられる。それぞれについて $A + B$ を求める。

- $1 \le T \le 5 \times 10^5$
- $-10^{37} \le A, B \le 10^{37}$

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

64 ビットに収まらないので、`i128` で読んで足す。 $\lvert A + B \rvert \le 2 \cdot 10^{37}$ は、`i128` の範囲（約 $1.7 \cdot 10^{38}$ まで）に収まる。

## 実装例

### Rust

[`examples/library_checker_many_aplusb_128bit.rs`](../../examples/library_checker_many_aplusb_128bit.rs)

```rust
use competition::Scanner;
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..sc.usize() {
        writeln!(out, "{}", sc.i128() + sc.i128())?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
```

### Nim

Nim 版はない。Nim には 128 ビット整数の標準の入出力がなく、ライブラリでも扱わない。
