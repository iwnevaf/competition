# 累積和

更新のない列から、区間の和を $O(1)$ で求める。累積和を列で返す関数 `prefix_sums` と、和以外の演算（群）でも区間を集約できる構造体 `PrefixSums` がある。

**使い分け:** 和だけで足り、差 `s[r] - s[l]` を自分で書くなら `prefix_sums`、`a.fold(l..r)` と書きたいか、元の値も読みたいか、和以外の演算を使うなら `PrefixSums` を選ぶ。一点の更新があるなら [`FenwickTree`](../fenwick-tree/README.md)、逆元のない演算（最小値など）なら [`SegmentTree`](../segment-tree/README.md) を使う。照会の行は、どれも `a.fold(l..r)` で同じになる。

- ソース: [Rust](../../../src/prefix_sums.rs) · [Nim](../../../nim/src/competition/prefix_sums.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [静的な区間和](../../examples/library_checker_static_range_sum.md) | `prefix_sums`、`from_unsigned`・`fold` |
| [文字の出現回数](../../examples/prefix_sums_count.md) | `from_unsigned`・`fold` |
| [一次関数の区間合成](../../examples/prefix_sums_composite.md) | 自作の群、`new`・`fold` |

```rust
use competition::{Additive, PrefixSums, prefix_sums};

let s = prefix_sums([3_i64, -1, 4], 0);
assert_eq!(s, [0, 3, 2, 6]);
assert_eq!(s[3] - s[1], 3); // -1 + 4

let a = PrefixSums::new([3_i64, -1, 4], Additive::new());
assert_eq!(a.fold(1..3), 3);
assert_eq!(a[1], -1);
```

```nim
import competition

let s = [3, -1, 4].prefixSums
doAssert s == @[0, 3, 2, 6]
doAssert s[3] - s[1] == 3 # -1 + 4

let a = initPrefixSums([3, -1, 4], Additive[int]())
doAssert a.fold(1 ..< 3) == 3
doAssert a[1] == -1
```

## 状態

入力の列を $v = (v_0, \dots, v_{n-1})$ とする。`PrefixSums` は、この列と群 $(M, \cdot, e)$ を表す。

- 演算 $\cdot$ は結合則を満たし、単位元 $e$ と、すべての $x \in M$ に $x^{-1} \cdot x = x \cdot x^{-1} = e$ となる逆元 $x^{-1}$ がある。可換でなくてもよい。
- 先頭 $k$ 個を演算した値を $P_k = v_0 \cdot v_1 \cdots v_{k-1}$ （ $P_0 = e$ ）と書く。
- 列と長さ $n$ は、構築後に変わらない。更新の操作はない。
- **値の範囲:** 先頭からの和 $P_0, \dots, P_n$ も計算する。区間の値だけでなく、すべての $P_k$ が値の型で表せるものとする。`PrefixSums` で符号付き整数の和を使うときは、 $-P_k$ も計算するので、 $P_k$ が型の最小値であってもいけない。

計算量は、演算・逆元・値の移動を $O(1)$ とした場合の値である。

## 累積和の列

| Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|
| `prefix_sums(values, zero)` | `values.prefixSums(zero)` | 長さ $n + 1$ の列 $(s_0, \dots, s_n)$ 。 $s_k = v_0 + v_1 + \dots + v_{k-1}$ | $O(n)$ |

- 半開区間 $[l, r)$ の和は $s_r - s_l$ で求める。
- `zero` には加法の単位元（ $0$ ）を渡す。これが $s_0$ になる。空の列では `[zero]` を返す。
- **Rust:** `use competition::PrefixSumsExt;` があれば、`values.iter().copied().prefix_sums(0)` のように、イテレータのメソッドとしても呼べる。値の型は `Clone + Add` を満たすものとする。
- **Nim:** `values.prefixSums` のように `zero` を省くと、`zero(T)` を使う。
- `filter` などで絞り込んだ列を渡した場合、区間の添字は、絞り込んだ後の列での位置になる。

```rust
pub fn prefix_sums<T>(values: impl IntoIterator<Item = T>, zero: T) -> Vec<T>
where
    T: Clone + Add<Output = T>;
fn prefix_sums(self, zero: Self::Item) -> Vec<Self::Item>;  // PrefixSumsExt
```

```nim
proc prefixSums*[C, T](values: C; zero: T): seq[T]
proc prefixSums*[C](values: C): auto
```

## 構築

| Rust | Nim | 返す値 |
|---|---|---|
| `PrefixSums::new(values, m)` | `initPrefixSums(values, m)` | 列 `values` と、群 `m` を表す `PrefixSums` |
| `PrefixSums::from_unsigned(values)` | なし | 符号なし整数の列を、同じ幅の符号付き整数に直した、加法の `PrefixSums` |

- どちらも時間・空間は $O(n)$ 。`values` は有限の列で、1 回だけ先頭から読む。空でもよい。
- `m` には、和なら `Additive::new()`・`Additive[int]()` を渡す。他の演算は、[モノイド](../monoid/README.md)の型に逆元 `inv` も定義して使う。`Min`・`Max` のように逆元のない演算では、コンパイルエラーになる。
- `Additive<u64>` のような符号なし整数の和も、逆元がないので使えない。符号付きの型で読むか、`from_unsigned` を使う。

**`from_unsigned`** は、`u32` を `i32`、`u64` を `i64`、`usize` を `isize` に変換する（`u8`・`u16`・`u128` も同様）。`fold` も変換先の型で返す。

- 変換先に収まらない要素を読むと、パニックする。
- $P_k$ が変換先に収まらない入力は対象外とする。**`u32` で読んだ値を渡すと、和の上限は約 $2.1 \times 10^9$ になる。** $10^9$ 程度の値は `u64` か `i64` で読む。
- Nim では、整数をふつう `int` で持つので用意していない。符号なしの値は `values.iter.map(x => x.int)` のように直して渡す。

```rust
pub struct PrefixSums<M: Monoid> { /* 非公開 */ }

pub fn new(values: impl IntoIterator<Item = M::Value>, monoid: M) -> Self;  // M: Group
pub fn from_unsigned<T>(values: impl IntoIterator<Item = T>) -> Self
where
    T: UnsignedToSigned<Signed = S>;                                        // M = Additive<S>
```

```nim
type PrefixSums*[M] = object
proc initPrefixSums*[C, M](values: C; m: M): PrefixSums[M]
```

## 区間の集約

| 操作 | Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 区間 | `a.fold(l..r)` | `a.fold(l ..< r)` | $v_l \cdot v_{l+1} \cdots v_{r-1}$ 。 $l = r$ なら $e$ | $O(1)$ |
| 全体 | `a.fold(..)` | `a.fold` | $v_0 \cdots v_{n-1}$ | $O(1)$ |

- 区間は $0 \le l \le r \le n$ とする。それ以外では、Rust ではパニックし、Nim では `Defect` になる。Rust の `..=usize::MAX` のように、半開区間に直すと添字があふれる範囲でもパニックする。
- Rust では `l..`・`..r`・`l..=r`、Nim では `l .. r`（両端を含む）・`l .. ^1` なども使える。

```rust
pub fn fold(&self, range: impl RangeBounds<usize>) -> M::Value;
```

```nim
proc fold*[M, A, B](a: PrefixSums[M]; range: HSlice[A, B]): Value(M)
proc fold*[M](a: PrefixSums[M]): Value(M)
```

## 読み取り

元の列の値を読む。どれも $O(1)$ （`entries` は全体で $O(n)$ ）。

| 操作 | Rust（必要な `use`） | Nim | 返す値 |
|---|---|---|---|
| 1 要素 | `a[i]` | `a[i]` | $v_i$ 。範囲外なら、Rust ではパニックし、Nim では `Defect` |
| 範囲外かもしれない 1 要素 | `a.lookup(&i)`（`LookupExt`） | `a.lookup(i)` | $0 \le i < n$ なら $v_i$ 、そうでなければ `None`・`none` |
| 添字の判定 | `a.has_key(&i)`（`HasKeyExt`） | `a.hasKey(i)` | $0 \le i < n$ か |
| 列の全体 | `a.as_slice()` | `a.values` | $(v_0, \dots, v_{n-1})$ |
| 添字と値の列挙 | `a.entries()`（`EntriesExt`） | `a.entries` | $(i, v_i)$ を $i$ の昇順に返すイテレータ |
| 長さ・空か | `a.len()`・`a.is_empty()` | `a.len`・`a.isEmpty` | $n$ ・ $n = 0$ か |

`lookup` は、Rust では参照を、Nim では値の複製を返す。Nim の `a.values` を変数で受けると、列の全体が複製される。

```rust
fn index(&self, index: usize) -> &M::Value;                      // a[i]（Index<usize>）
fn lookup(&self, key: &usize) -> Option<&M::Value>;              // LookupExt
fn has_key(&self, key: &usize) -> bool;                          // HasKeyExt
fn entries(&self) -> impl Iterator<Item = (usize, &M::Value)>;   // EntriesExt
pub fn as_slice(&self) -> &[M::Value];
pub fn len(&self) -> usize;
pub fn is_empty(&self) -> bool;
```

```nim
proc `[]`*[M](a: PrefixSums[M]; i: int): lent Value(M)
proc lookup*[M](a: PrefixSums[M]; i: int): Option[Value(M)]
proc hasKey*[M](a: PrefixSums[M]; i: int): bool
proc values*[M](a: PrefixSums[M]): lent seq[Value(M)]
template entries*[M](a: PrefixSums[M]): untyped
proc len*[M](a: PrefixSums[M]): int
proc isEmpty*[M](a: PrefixSums[M]): bool
```
