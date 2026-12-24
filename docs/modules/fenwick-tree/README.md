# Fenwick 木（FenwickTree）

列の要素を更新しながら、先頭からの区間（接頭辞）の値を演算でまとめた結果を $O(\log n)$ で求める。演算は、結合則と交換則を満たし単位元があるもの（可換モノイド）とする。和のように逆元もあれば、任意の区間を集約できる。

**使い分け:** 更新がないなら、区間の集約が $O(1)$ の [`PrefixSums`](../prefix-sums/README.md) を使える。可換でない演算や、逆元のない演算（最小値など）で任意の区間を集約するなら、[`SegmentTree`](../segment-tree/README.md) を使う。

- ソース: [Rust](../../../src/fenwick_tree.rs) · [Nim](../../../nim/src/competition/fenwick_tree.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [一点加算・区間和](../../examples/library_checker_point_add_range_sum.md) | `add_at`・`fold` |
| [一点の更新と区間和](../../examples/fenwick_point_updates.md) | `add_at`・`set`・`a[i]`・`fold` |
| [転倒数](../../examples/fenwick_inversion.md) | `with_len`・`add_at`・`prefix_fold` |
| [増加部分列の重みの最大値](../../examples/fenwick_max_increasing_sum.md) | `Max`、`chmax_at`・`prefix_fold` |

```rust
use competition::{AddAtExt, Additive, FenwickTree};

let mut a = FenwickTree::new([3_i64, 1, 4], Additive::new());
a.add_at(1, 9);
assert_eq!(a.prefix_fold(2), 13); // a[0] + a[1]
assert_eq!(a.fold(1..3), 14);
```

```nim
import competition

var a = [3, 1, 4].fenwickTree(Additive[int]())
a.addAt(1, 9)
doAssert a.prefixFold(2) == 13 # a[0] + a[1]
doAssert a.fold(1 ..< 3) == 14
```

## 状態

木 `a` は、長さ $n$ の列 $(a_0, \dots, a_{n-1})$ と、可換モノイド $(M, \cdot, e)$ を表す。

- 演算 $\cdot$ は結合則と交換則 $x \cdot y = y \cdot x$ を満たし、 $e$ はその単位元とする。
- すべての $x \in M$ に $x \cdot x^{-1} = e$ となる逆元 $x^{-1}$ があるもの（可換群）では、使える操作が増える。
- 添字は 0 始まり。長さ $n$ は構築後に変わらない。以下では、値の置き換えを $\leftarrow$ で表す。
- **値の範囲:** 構築と更新では、照会しない区間の値も計算する。連続するどの区間の値も、値の型で表せるものとする。可換群では、逆元と、`set` の差 $a_i^{-1} \cdot x$ 、`swap` の差 $a_i^{-1} \cdot a_j$ とその逆元も表せるものとする。符号付き整数の和では、どの区間の値も、`swap` の差も、型の最小値にならないようにする。
- `op` がパニックした（Nim では例外や `Defect` を送出した）後の木の状態は定めない。

演算ごとに使える操作は次のとおり。使えない組み合わせはコンパイルエラーになる。

| 演算 | Rust | Nim | 使える操作 |
|---|---|---|---|
| 符号付き整数・[`Fp`](../prime-field/README.md)・[有理数](../rational/README.md)の和 | `Additive::<i64>::new()` | `Additive[int]()` | `chmin_at`・`chmax_at` 以外のすべて |
| 符号なし整数の和 | `Additive::<usize>::new()` | `Additive[uint]()` | `op_at`・`add_at`・`prefix_fold`・読み取り |
| 最小値 | `Min::<i64>::new()` | `Min[int]()` | `op_at`・`chmin_at`・`prefix_fold`・読み取り |
| 最大値 | `Max::<i64>::new()` | `Max[int]()` | `op_at`・`chmax_at`・`prefix_fold`・読み取り |

自作の演算を使うには、[モノイド](../monoid/README.md)の型に加えて、可換であることを宣言する。Rust では `impl Commutative for M {}`、Nim では `template isCommutative(M: typedesc[MyOp]): bool = true` と書く（[代数構造](../algebra/README.md#可換性と逆元)）。

計算量は、演算・単位元の生成・値の移動を $O(1)$ とした場合の値である。

## 構築

有限の列 `values` $= (v_0, \dots, v_{n-1})$ か長さ `n` と、演算 `m` を受け取り、木を返す。時間・空間は $O(n)$ 。

| Rust | Nim | 返す木の状態 |
|---|---|---|
| `FenwickTree::new(values, m)` | `values.fenwickTree(m)` | $a_i = v_i$ |
| `FenwickTree::with_len(n, m)` | `initFenwickTree(n, m)` | $a_i = e$ |

- `values` は 1 回だけ先頭から読む。空でもよい。Nim で `n` が負なら `Defect` になる。
- Rust では、`fenwick_tree(values, m)` と `iter.fenwick_tree(m)`（`use competition::FenwickTreeExt;`）も `new` と同じ木を返す。

```rust
pub struct FenwickTree<M: Commutative> { /* 非公開 */ }

pub fn new(values: impl IntoIterator<Item = M::Value>, monoid: M) -> Self;
pub fn with_len(n: usize, monoid: M) -> Self;

pub fn fenwick_tree<M: Commutative>(
    values: impl IntoIterator<Item = M::Value>,
    monoid: M,
) -> FenwickTree<M>;

fn fenwick_tree<M>(self, monoid: M) -> FenwickTree<M>;  // FenwickTreeExt
```

```nim
type FenwickTree*[M] = object
proc fenwickTree*[C, M](values: C; m: M): FenwickTree[M]
proc initFenwickTree*[M](n: int; m: M): FenwickTree[M]
```

## 更新

どの操作も $O(\log n)$ 。

| 操作 | Rust（必要な `use`） | Nim | 定義 | 戻り値 | 使える演算 |
|---|---|---|---|---|---|
| 演算 | `a.op_at(i, x)` | `a.opAt(i, x)` | $a_i \leftarrow a_i \cdot x$ | なし | すべて |
| 加算 | `a.add_at(i, x)`（`AddAtExt`） | `a.addAt(i, x)` | $a_i \leftarrow a_i + x$ | なし | `Additive` |
| 代入 | `a.set(i, x)` | `a.set(i, x)` | $a_i \leftarrow x$ | なし | 逆元のあるもの |
| 交換 | `a.swap(i, j)` | `a.swap(i, j)` | $(a_i, a_j) \leftarrow (a_j, a_i)$ | なし | 逆元のあるもの |
| 最小値で更新 | `a.chmin_at(i, x)`（`ChminAtExt`） | `a.chminAt(i, x)` | $x < a_i$ なら $a_i \leftarrow x$ | 置き換えたか | `Min` |
| 最大値で更新 | `a.chmax_at(i, x)`（`ChmaxAtExt`） | `a.chmaxAt(i, x)` | $x > a_i$ なら $a_i \leftarrow x$ | 置き換えたか | `Max` |

- **前提:** $0 \le i < n$ （交換では $0 \le j < n$ も）。範囲外なら、何も変更せずに Rust ではパニックし、Nim では `Defect` になる。
- `a[i] = x` や `a[i] += x` とは書けない。
- `Min` の木の値を大きくする、`Max` の木の値を小さくする更新はできない。必要なら `SegmentTree` を使う。

```rust
pub fn op_at(&mut self, i: usize, x: M::Value);
pub fn set(&mut self, i: usize, x: M::Value);           // M: Commutative + Group
pub fn swap(&mut self, i: usize, j: usize);             // M: Commutative + Group
fn add_at(&mut self, i: usize, x: M::Value);            // AddAtExt
fn chmin_at(&mut self, i: usize, x: M::Value) -> bool;  // ChminAtExt
fn chmax_at(&mut self, i: usize, x: M::Value) -> bool;  // ChmaxAtExt
```

```nim
proc opAt*[M](a: var FenwickTree[M]; i: int; x: Value(M))
proc set*[M](a: var FenwickTree[M]; i: int; x: sink Value(M))
proc swap*[M](a: var FenwickTree[M]; i, j: int)
proc addAt*[T](a: var FenwickTree[Additive[T]]; i: int; delta: T)
proc chminAt*[T](a: var FenwickTree[Min[T]]; i: int; x: T): bool {.discardable.}
proc chmaxAt*[T](a: var FenwickTree[Max[T]]; i: int; x: T): bool {.discardable.}
```

## 集約

どの操作も $O(\log n)$ 。

| 操作 | Rust | Nim | 返す値 | 使える演算 |
|---|---|---|---|---|
| 接頭辞 | `a.prefix_fold(r)` | `a.prefixFold(r)` | $a_0 \cdot a_1 \cdots a_{r-1}$ 。 $r = 0$ なら $e$ | すべて |
| 区間 | `a.fold(l..r)` | `a.fold(l ..< r)` | $a_l \cdot a_{l+1} \cdots a_{r-1}$ 。 $l = r$ なら $e$ | 逆元のあるもの |

- `prefix_fold` の引数は個数である。 $a_r$ は含まない。先頭から位置 $i$ までを集約するには `prefix_fold(i + 1)` と書く。
- $0 \le l \le r \le n$ とする。それ以外では、Rust ではパニックし、Nim では `Defect` になる。Rust の `..=usize::MAX` のように、半開区間に直すと添字があふれる範囲でもパニックする。
- 範囲は、Rust では `..`・`l..`・`..r`・`l..=r`、Nim では `l .. r`（両端を含む）・`l .. ^1` でも指定できる。Nim の引数なしの `a.fold` は、列の全体を集約する。

```rust
pub fn prefix_fold(&self, r: usize) -> M::Value;
pub fn fold(&self, range: impl RangeBounds<usize>) -> M::Value;  // M: Commutative + Group
```

```nim
proc prefixFold*[M](a: FenwickTree[M]; r: int): Value(M)
proc fold*[M, A, B](a: FenwickTree[M]; range: HSlice[A, B]): Value(M)
proc fold*[M](a: FenwickTree[M]): Value(M)
```

## 読み取り

現在の値を読む。どれも $O(1)$ （`entries` は全体で $O(n)$ ）。

| 操作 | Rust（必要な `use`） | Nim | 返す値 |
|---|---|---|---|
| 1 要素 | `a[i]` | `a[i]` | $a_i$ 。範囲外なら、Rust ではパニックし、Nim では `Defect` |
| 範囲外かもしれない 1 要素 | `a.lookup(&i)`（`LookupExt`） | `a.lookup(i)` | $0 \le i < n$ なら $a_i$ 、そうでなければ `None`・`none` |
| 添字の判定 | `a.has_key(&i)`（`HasKeyExt`） | `a.hasKey(i)` | $0 \le i < n$ か |
| 列の全体 | `a.as_slice()` | `a.values` | $(a_0, \dots, a_{n-1})$ |
| 添字と値の列挙 | `a.entries()`（`EntriesExt`） | `a.entries` | $(i, a_i)$ を $i$ の昇順に返すイテレータ |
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
proc `[]`*[M](a: FenwickTree[M]; i: int): lent Value(M)
proc lookup*[M](a: FenwickTree[M]; i: int): Option[Value(M)]
proc hasKey*[M](a: FenwickTree[M]; i: int): bool
proc values*[M](a: FenwickTree[M]): lent seq[Value(M)]
template entries*[M](a: FenwickTree[M]): untyped
proc len*[M](a: FenwickTree[M]): int
proc isEmpty*[M](a: FenwickTree[M]): bool
```
