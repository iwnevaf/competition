# 素数の列挙

[Library Checker: Enumerate Primes](https://judge.yosupo.jp/problem/enumerate_primes)（問題 ID `enumerate_primes`）

使うモジュール: [素因数分解](../modules/prime-factorization/README.md)、[Scanner](../modules/scanner/README.md)

## 問題の要約

整数 $N, A, B$ が与えられる。 $N$ 以下の素数を昇順に $p_0, p_1, \dots$ とするとき、素数の個数と、 $p_{Ai + B}$ （ $i = 0, 1, \dots$ ）の形で表される素数の個数と、その一覧を出力する。

制約は $1 \le N \le 5 \times 10^8$ 、 $0 \le B < A \le N$ である。

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

`primes_up_to` で $N$ 以下の素数をすべて求め、先頭の $B$ 個を飛ばして $A$ 個おきに取り出す。計算量は $O(N \log \log N)$ 。

## 実装例

### Rust

[`examples/library_checker_enumerate_primes.rs`](../../examples/library_checker_enumerate_primes.rs)

```rust
use competition::{Scanner, primes_up_to};
use std::fmt::Write;

fn solve(sc: &mut Scanner) -> String {
    let (n, a, b) = (sc.usize(), sc.usize(), sc.usize());
    let primes = primes_up_to(n);
    let selected: Vec<usize> = primes.iter().copied().skip(b).step_by(a).collect();

    let mut output = format!("{} {}\n", primes.len(), selected.len());
    for p in selected {
        write!(output, "{p} ").unwrap();
    }
    output.push('\n');
    output
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&mut Scanner::new(input)));
}
```

### Nim

[`nim/examples/library_checker_enumerate_primes.nim`](../../nim/examples/library_checker_enumerate_primes.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, a, b) = (sc.nextInt, sc.nextInt, sc.nextInt)
  let primes = primesUpTo(n)
  let selected = primes.iter.skip(b).stepBy(a).collect
  stdout.writeLine primes.len, " ", selected.len
  for p in selected: stdout.write p, " "
  stdout.write "\n"

solve(initScanner(stdin.readAll))
```
