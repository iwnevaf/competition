# セグメント木（SegmentTree）

列の要素を更新しながら、連続する区間の値を演算で左から順にまとめた結果を $O(\log n)$ で求める。演算は、和・最小値・最大値・一次関数の合成など、結合則を満たし単位元があるもの（モノイド）なら何でもよい。可換でなくてもよい。

- ソース: [Rust](../../../src/segment_tree.rs) · [Nim](../../../nim/src/competition/segment_tree.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [一点加算・区間和](../../examples/library_checker_point_add_range_sum.md) | `add_at`・`fold` |
| [一点代入・区間の一次関数合成](../../examples/library_checker_point_set_range_composite.md) | 自作のモノイド、`set`・`fold` |
| [一点更新・区間の最小値](../../examples/segment_tree_range_min.md) | `chmin_at`・`set`・`fold`・`a[i]` |

```rust
use competition::{AddAtExt, Additive, SegmentTree};

let mut a = SegmentTree::new([3_i64, 1, 4], Additive::new());
a.add_at(1, 9);
assert_eq!(a.fold(0..2), 13);
```

```nim
import competition

var a = [3, 1, 4].segmentTree(Additive[int]())
a.addAt(1, 9)
doAssert a.fold(0 ..< 2) == 13
```

## 状態

木 `a` は、長さ $n$ の列とモノイド $(M, \cdot, e)$ を表す。

$$
a = (a_0, a_1, \dots, a_{n-1}), \qquad a_i \in M
$$

- $M$ は値の集合、$\cdot$ は演算、$e$ は単位元。すべての $x, y, z \in M$ について $(x \cdot y) \cdot z = x \cdot (y \cdot z)$ と $e \cdot x = x \cdot e = x$ が成り立つものとする。
- 添字は 0 始まり。長さ $n$ は構築後に変わらない。
- $x \leftarrow y$ は、$x$ を $y$ に置き換えることを表す。

演算には、次のものか[自作のモノイド](../../monoid.md)を渡す。

| Rust | Nim | $x \cdot y$ | $e$ |
|---|---|---|---|
| `Additive::<i64>::new()` | `Additive[int]()` | $x + y$ | $0$ |
| `Min::<i64>::new()` | `Min[int]()` | $\min(x, y)$ | 型の最大値 |
| `Max::<i64>::new()` | `Max[int]()` | $\max(x, y)$ | 型の最小値 |

以下の計算量は、演算・単位元の生成・値の扱いを $O(1)$ とした場合の値である。

## 構築

`values` は有限の列 $(v_0, \dots, v_{n-1})$、`m` はモノイドを表す値。どの操作も木を返し、時間・空間は $O(n)$。

| Rust | Nim | 返す木の状態 |
|---|---|---|
| `SegmentTree::new(values, m)`、`segment_tree(values, m)`、`values.segment_tree(m)` | `values.segmentTree(m)` | $a_i = v_i \quad (0 \le i < n)$ |
| `SegmentTree::with_len(n, m)` | `initSegmentTree(n, m)` | $a_i = e \quad (0 \le i < n)$ |

- Rust の 3 つの書き方は同じ結果になる。`values.segment_tree(m)` はイテレータのメソッドで、`use competition::SegmentTreeExt;` が要る。
- `values` は 1 回だけ先頭から読む。空でもよい。
- Nim で `n` が負なら `Defect` になる。

## 更新

どの操作も $O(\log n)$ で、戻った時点ですべての読み取りと集約に反映されている。

| 操作 | Rust | Nim | 定義 | 使えるモノイド |
|---|---|---|---|---|
| 代入 | `a.set(i, x)` | `a.set(i, x)` | $a_i \leftarrow x$ | すべて |
| 演算 | `a.op_at(i, x)` | `a.opAt(i, x)` | $a_i \leftarrow a_i \cdot x$ | すべて |
| 加算 | `a.add_at(i, x)` | `a.addAt(i, x)` | $a_i \leftarrow a_i + x$ | `Additive` |
| 最小値で更新 | `a.chmin_at(i, x)` | `a.chminAt(i, x)` | $x < a_i$ なら $a_i \leftarrow x$ | `Min` |
| 最大値で更新 | `a.chmax_at(i, x)` | `a.chmaxAt(i, x)` | $x > a_i$ なら $a_i \leftarrow x$ | `Max` |
| 交換 | `a.swap(i, j)` | `a.swap(i, j)` | $(a_i, a_j) \leftarrow (a_j, a_i)$ | すべて |

- **前提:** $0 \le i < n$（交換では $0 \le j < n$ も）。範囲外なら、何も変更せずに Rust ではパニックし、Nim では `Defect` になる。
- **戻り値:** 最小値・最大値での更新は、置き換えたら `true`、置き換えなければ `false` を返す。同じ値では置き換えない。戻り値は捨ててよい。他の操作は何も返さない。
- **Rust の `use`:** `add_at` には `AddAtExt`、`chmin_at` には `ChminAtExt`、`chmax_at` には `ChmaxAtExt` が要る。
- `a[i] = x` や `a[i] += x` とは書けない。現在の値から計算して代入するときは `a.set(i, f(&a[i]))`（Nim では `a.set(i, f(a[i]))`）と書く。

## 区間の集約

| 操作 | Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 区間 | `a.fold(l..r)` | `a.fold(l ..< r)` | $a_l \cdot a_{l+1} \cdots a_{r-1}$ | $O(\log n)$ |
| 全体 | `a.fold_all()` | `a.foldAll` | $a_0 \cdot a_1 \cdots a_{n-1}$ | $O(1)$ |

- **前提:** $0 \le l \le r \le n$。満たさなければ、Rust ではパニックし、Nim では `Defect` になる。
- **空の区間:** $l = r$ なら $e$ を返す。$n = 0$ のときの全体の集約も $e$ になる。
- **範囲の書き方:** Rust では `..`・`l..`・`..r`・`l..=r` なども使える。Nim では、両端を含む `l .. r`、末尾までの `l .. ^1`、全体を表す引数なしの `a.fold` も使える。
- `fold_all` は、Rust では値への参照を返す。
- 集約した値と、その計算の途中で作る値は、値の型で表せるものとする。

## 読み取り

| 操作 | Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 1 要素 | `a[i]` | `a[i]` | $a_i$ | $O(1)$ |
| 範囲外かもしれない 1 要素 | `a.lookup(&i)` | `a.lookup(i)` | $0 \le i < n$ なら $a_i$、そうでなければ `None`・`none` | $O(1)$ |
| 添字の判定 | `a.has_key(&i)` | `a.hasKey(i)` | $0 \le i < n$ かどうか | $O(1)$ |
| 列の全体 | `a.as_slice()` | `a.values` | $(a_0, \dots, a_{n-1})$ | $O(1)$ |
| 添字と値の列挙 | `a.entries()` | `a.entries` | $(0, a_0), \dots, (n-1, a_{n-1})$ をこの順に返すイテレータ | 全体で $O(n)$ |
| 長さ | `a.len()` | `a.len` | $n$ | $O(1)$ |
| 空かどうか | `a.is_empty()` | `a.isEmpty` | $n = 0$ かどうか | $O(1)$ |

- `a[i]` は $0 \le i < n$ を前提とし、範囲外なら Rust ではパニックし、Nim では `Defect` になる。
- **Rust の `use`:** `lookup` には `LookupExt`、`has_key` には `HasKeyExt`、`entries` には `EntriesExt` が要る。
- `lookup` は、Rust では参照を、Nim では値の複製を `Option` に入れて返す。

## シグネチャ

### Rust

`SegmentTree` のメソッドと、構築の関数。

```rust
impl<M: Monoid> SegmentTree<M> {
    pub fn new(values: impl IntoIterator<Item = M::Value>, monoid: M) -> Self;
    pub fn with_len(n: usize, monoid: M) -> Self;
    pub fn set(&mut self, i: usize, x: M::Value);
    pub fn op_at(&mut self, i: usize, x: M::Value);
    pub fn swap(&mut self, i: usize, j: usize);
    pub fn fold(&self, range: impl RangeBounds<usize>) -> M::Value;
    pub fn fold_all(&self) -> &M::Value;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn as_slice(&self) -> &[M::Value];
}

pub fn segment_tree<M: Monoid>(
    values: impl IntoIterator<Item = M::Value>,
    monoid: M,
) -> SegmentTree<M>;
```

トレイトのメソッド。`V` は値の型 `M::Value` を表す。イテレータの `segment_tree` を含むトレイトの定義は[内部の文書](internals.md#rust-のトレイト)にある。

```rust
fn add_at(&mut self, key: usize, delta: V);              // AddAtExt
fn chmin_at(&mut self, key: usize, value: V) -> bool;    // ChminAtExt
fn chmax_at(&mut self, key: usize, value: V) -> bool;    // ChmaxAtExt
fn lookup(&self, key: &usize) -> Option<&V>;             // LookupExt
fn has_key(&self, key: &usize) -> bool;                  // HasKeyExt
fn entries(&self) -> impl Iterator<Item = (usize, &V)>;  // EntriesExt
```

### Nim

`Value(M)` はモノイド `M` の値の型を表す。

```nim
proc segmentTree*[C, M](values: C; m: M): SegmentTree[M]
proc initSegmentTree*[M](n: int; m: M): SegmentTree[M]

proc set*[M](a: var SegmentTree[M]; i: int; x: sink Value(M))
proc opAt*[M](a: var SegmentTree[M]; i: int; x: Value(M))
proc addAt*[T](a: var SegmentTree[Additive[T]]; i: int; delta: T)
proc chminAt*[T](a: var SegmentTree[Min[T]]; i: int; x: T): bool {.discardable.}
proc chmaxAt*[T](a: var SegmentTree[Max[T]]; i: int; x: T): bool {.discardable.}
proc swap*[M](a: var SegmentTree[M]; i, j: int)

proc fold*[M, A, B](a: SegmentTree[M]; range: HSlice[A, B]): Value(M)
proc fold*[M](a: SegmentTree[M]): Value(M)
proc foldAll*[M](a: SegmentTree[M]): lent Value(M)

proc `[]`*[M](a: SegmentTree[M]; i: int): lent Value(M)
proc lookup*[M](a: SegmentTree[M]; i: int): Option[Value(M)]
proc hasKey*[M](a: SegmentTree[M]; i: int): bool
proc values*[M](a: SegmentTree[M]): lent seq[Value(M)]
template entries*[M](a: SegmentTree[M]): untyped
proc len*[M](a: SegmentTree[M]): int
proc isEmpty*[M](a: SegmentTree[M]): bool
```
