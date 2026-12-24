# chmin・chmax

変数を「より小さい（大きい）値で更新する」操作を 1 行で書き、更新したかどうかを真偽値で受け取る。

**使い分け:** 2 つの値の小さい方・大きい方が欲しいだけなら [`min`・`max`](../min-max/README.md) を使う。データ構造の要素を更新するなら、[`chmin_at`・`chmax_at`](../collection/README.md) を使う。

- ソース: [Rust](../../../src/chmin_chmax.rs) · [Nim](../../../nim/src/competition/chmin_chmax.nim)
- 内部: [トレイト、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [階段を上る最小費用](../../examples/chmin_dp.md) | `chmin!` |

```rust
use competition::{ChminChmax, chmin};

let mut dp = vec![0, 100];
assert!(chmin!(dp[1], dp[0] + 5));
assert_eq!(dp, [0, 5]);

let mut best = 3;
assert!(!best.chmax(2));
assert_eq!(best, 3);
```

```nim
import competition

var dp = @[0, 100]
doAssert chmin(dp[1], dp[0] + 5)
doAssert dp == @[0, 5]

var best = 3
best.chmax(2) # 戻り値は使わなくてよい
doAssert best == 3
```

## 入力

更新する変数 $t$ と、候補の値 $v$ を受け取る。どちらも、大小を比べられる同じ型とする。浮動小数点数も使える。

## 更新

| 操作 | Rust | Nim | 状態の変化 | 返す値 |
|---|---|---|---|---|
| 小さければ更新 | `chmin!(t, v)`、`t.chmin(v)`、`chmin(&mut t, v)` | `chmin(t, v)` | $t \leftarrow \min(t, v)$ | $v < t$ だったか |
| 大きければ更新 | `chmax!(t, v)`、`t.chmax(v)`、`chmax(&mut t, v)` | `chmax(t, v)` | $t \leftarrow \max(t, v)$ | $v > t$ だったか |

- 値が等しいときは更新せず、偽を返す。等しくても区別できる型では、元の値が残る。
- `NaN` を含み、比較が成り立たないときも、更新せずに偽を返す。
- 比較 1 回と、更新するときの代入 1 回で済む。
- **Rust:** 3 つの書き方は同じ動作をする。同じ配列の要素から値を求めるとき（`dp[i]` を `dp[j] + cost` で更新するなど）は、マクロ `chmin!` を使う。`dp` が `Vec` なら、`dp[i].chmin(dp[j] + cost)` は `dp` を二重に借用するのでコンパイルできない（固定長の配列では通る）。マクロは、値、更新先の順に各式を 1 回だけ評価する。メソッドの形には `use competition::ChminChmax;` が要る。
- **Nim:** 更新先を、値より先に評価する（Rust のマクロとは逆）。両方の式で入力を読むときは、値を先に変数へ入れる。`v` の式の中で、`t` を含む `seq` の長さを変えてはならない。

```rust
macro_rules! chmin { ($target:expr, $value:expr $(,)?) => { /* … */ }; }  // chmax も同じ形

pub fn chmin<T: PartialOrd>(target: &mut T, value: T) -> bool;
pub fn chmax<T: PartialOrd>(target: &mut T, value: T) -> bool;

fn chmin(&mut self, value: Self) -> bool;  // ChminChmax
fn chmax(&mut self, value: Self) -> bool;  // ChminChmax
```

```nim
proc chmin*[T](target: var T; value: T): bool {.discardable, inline.}
proc chmax*[T](target: var T; value: T): bool {.discardable, inline.}
```
