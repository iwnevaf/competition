# A + B

[Library Checker: A + B](https://judge.yosupo.jp/problem/aplusb)（問題 ID `aplusb`）

使うモジュール: [Scanner](../modules/scanner/README.md)

## 問題の要約

2 つの整数 $A, B$ が与えられる。 $A + B$ を求める。

- $0 \le A, B \le 10^9$

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

`Scanner` で 2 つの整数を読み、和を出力する。

## 実装例

### Rust

[`examples/library_checker_aplusb.rs`](../../examples/library_checker_aplusb.rs)

```rust
use competition::Scanner;

fn solve(sc: &mut Scanner) -> u64 {
    sc.u64() + sc.u64()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}
```

### Nim

[`nim/examples/library_checker_aplusb.nim`](../../nim/examples/library_checker_aplusb.nim)

```nim
import competition

proc solve(sc: Scanner) =
  echo sc.nextInt + sc.nextInt

solve(initScanner(stdin.readAll))
```
