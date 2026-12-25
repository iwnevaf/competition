# 整数の k 乗根

[Library Checker: Kth Root (Integer)](https://judge.yosupo.jp/problem/kth_root_integer)（問題 ID `kth_root_integer`）

使うモジュール: [整数範囲の二分探索](../modules/binary-search/README.md)、[Scanner](../modules/scanner/README.md)

## 問題の要約

整数 $A$ と $K$ の組が $T$ 個与えられる。それぞれについて、 $X^K \le A$ を満たす最大の整数 $X$ を求める。

制約は $T \le 5 \times 10^5$ 、 $0 \le A < 2^{64}$ 、 $1 \le K \le 64$ である。

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

条件「 $x^K \le A$ 」は、 $x$ を大きくすると真から偽へ一度だけ変わる。 $K \ge 1$ なので $x = 0$ は常に条件を満たし、答えは $A$ 以下である。そこで $0$ 以上 $A$ 以下の範囲で `last_true` を使う。判定は 1 問あたり 64 回程度で済む。

$x^K$ は 64 ビットに収まらないことがある。Rust 版は `u128` で計算し、`checked_pow` があふれたら $A$ より大きいとみなす。範囲の終端 $A + 1$ も `u128` なら表せる。128 ビット整数のない Nim 版は、 $A$ を $x$ で $K$ 回割り、途中で $0$ になれば $x^K > A$ とみなす。範囲は、終端を計算しないように両端を含む `0'u64 .. a` で渡す。

## 実装例

### Rust

[`examples/library_checker_kth_root_integer.rs`](../../examples/library_checker_kth_root_integer.rs)

```rust
use competition::{BinarySearchRangeExt, Scanner};
use std::io::{self, Write};

fn kth_root(a: u64, k: u32) -> u64 {
    let limit = u128::from(a);
    let root = (0..limit + 1)
        .last_true(|base: u128| base.checked_pow(k).is_some_and(|power| power <= limit))
        .unwrap();
    u64::try_from(root).unwrap()
}

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..sc.usize() {
        writeln!(out, "{}", kth_root(sc.u64(), sc.u32()))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}
```

### Nim

[`nim/examples/library_checker_kth_root_integer.nim`](../../nim/examples/library_checker_kth_root_integer.nim)

```nim
import competition

proc fits(x: uint64; k: int; a: uint64): bool =
  if x <= 1: return x <= a
  var rest = a
  for _ in 0 ..< k:
    rest = rest div x
    if rest == 0: return false
  true

proc solve(sc: Scanner) =
  for _ in 0 ..< sc.nextInt:
    let (a, k) = (sc.read(uint64), sc.nextInt)
    stdout.writeLine lastTrue(0'u64 .. a, x => fits(x, k, a)).get

solve(initScanner(stdin.readAll))
```
