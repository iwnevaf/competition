# 整数の補助（GCD・LCM・除算）

最大公約数・最小公倍数と、負の数でも正しい切り捨て・切り上げの除算を求める。

**使い分け:** 法のある割り算には[有限体](../prime-field/README.md)を、約数の列挙や素因数分解には[素因数分解](../prime-factorization/README.md)を使う。

- ソース: [Rust](../../../src/integer.rs) · [Nim](../../../nim/src/competition/integer.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [約分と切り上げ](../../examples/integer_gcd_ceil_div.md) | `gcd`・`ceil_div` |

```rust
use competition::{ceil_div, floor_div, gcd, gcd_all, lcm};

assert_eq!(gcd(12, -18), 6);
assert_eq!(lcm(4, 6), 12);
assert_eq!(gcd_all([12, 18, 8]), 2);
assert_eq!((-7) / 2, -3); // 0 の方向へ丸める
assert_eq!(floor_div(-7, 2), -4);
assert_eq!(ceil_div(7, 2), 4);
```

```nim
import competition

doAssert gcd(12, -18) == 6
doAssert lcm(4, 6) == 12
doAssert [12, 18, 8].gcdAll == 2
doAssert -7 div 2 == -3 # 0 の方向へ丸める
doAssert floorDiv(-7, 2) == -4
doAssert ceilDiv(7, 2) == 4
```

## 入力

整数 $a, b$ 、または整数の列 $v = (v_0, \dots, v_{n-1})$ を受け取る。組み込みの整数型すべてで使える。 $a$ と $b$ は同じ型にする。

最大公約数・最小公倍数には、符号付き整数の最小値（ $-2^{63}$ など）を渡さない。絶対値が型に収まらないためで、結果は定めない。

## 最大公約数・最小公倍数

| 操作 | Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 最大公約数 | `gcd(a, b)`、`a.gcd(b)` | `gcd(a, b)` | $\gcd(\lvert a \rvert, \lvert b \rvert)$ | Rust は $O(\log \min(\lvert a \rvert, \lvert b \rvert))$ 、Nim は $O(\log \max(\lvert a \rvert, \lvert b \rvert))$ |
| 最小公倍数 | `lcm(a, b)`、`a.lcm(b)` | `lcm(a, b)` | $\mathrm{lcm}(\lvert a \rvert, \lvert b \rvert)$ | `gcd` と同じ |
| 列の最大公約数 | `gcd_all(v)`、`v.into_iter().gcd_all()` | `v.gcdAll` | $\gcd(\lvert v_0 \rvert, \dots, \lvert v_{n-1} \rvert)$ 。空なら $0$ | $O(n + \log \max \lvert v_i \rvert)$ |
| 列の最小公倍数 | `lcm_all(v)`、`v.into_iter().lcm_all()` | `v.lcmAll` | $\mathrm{lcm}(\lvert v_0 \rvert, \dots, \lvert v_{n-1} \rvert)$ 。空なら $1$ | `lcm` を $n$ 回 |

- 結果は負にならない。 $\gcd(a, 0) = \lvert a \rvert$ 、 $\gcd(0, 0) = 0$ 、 $\mathrm{lcm}(a, 0) = 0$ とする。
- **あふれ:** `lcm` は、結果が型に収まれば途中もあふれない。収まらないときは、Rust では乗算と同じ挙動（debug ビルドでパニック、release ビルドで値が回る）になり、Nim の符号付き整数では `Defect` になる。符号なし整数は、Nim では値が回る。`lcm_all` は、先頭からの途中の値も型に収まる必要がある。
- **Rust:** 参照の列は `v.iter().copied()` としてから渡す。

## 除算

| 操作 | Rust | Nim | 返す値 |
|---|---|---|---|
| 切り捨て | `floor_div(a, b)`、`a.floor_div(b)` | `floorDiv(a, b)` | $\lfloor a / b \rfloor$ （負の無限大の方向へ丸める） |
| 切り上げ | `ceil_div(a, b)`、`a.ceil_div(b)` | `ceilDiv(a, b)` | $\lceil a / b \rceil$ （正の無限大の方向へ丸める） |

- どちらも $O(1)$ 。 $a, b$ の符号の組み合わせによらず正しい。
- $b = 0$ では、Rust ではパニックし、Nim では `Defect` になる。
- 符号付き整数の最小値を $-1$ で割ると、商が型に収まらない。Rust ではパニックし、Nim では `Defect` になる。

## シグネチャ

```rust
pub fn gcd<T: Integer>(a: T, b: T) -> T;
pub fn lcm<T: Integer>(a: T, b: T) -> T;
pub fn gcd_all<T: Integer>(values: impl IntoIterator<Item = T>) -> T;
pub fn lcm_all<T: Integer>(values: impl IntoIterator<Item = T>) -> T;
pub fn floor_div<T: Integer>(a: T, b: T) -> T;
pub fn ceil_div<T: Integer>(a: T, b: T) -> T;
```

`a.gcd(b)` などのメソッドには `use competition::IntegerExt;`、`v.into_iter().gcd_all()` などには `use competition::IntegerIteratorExt;` が要る。

```nim
# 組み込みの整数型 T ごとに定義（gcd の一部は標準の math.gcd）
proc gcd*(a, b: T): T
proc lcm*(a, b: T): T
proc floorDiv*(a, b: T): T
proc ceilDiv*(a, b: T): T
proc gcdAll*[C](values: C): auto
proc lcmAll*[C](values: C): auto
```
