# セグメント木（SegmentTree）

列の要素を更新しながら、連続する区間の値を演算で左から順にまとめた結果（以下、区間の集約）を $O(\log n)$ で求める。演算は、和・最小値・最大値・一次関数の合成など、結合則を満たし単位元があるもの（モノイド）なら何でもよい。可換でなくてもよい。

**使い分け:** 更新がなく、演算に逆元があるなら、区間の集約が $O(1)$ の [`PrefixSums`](../prefix-sums/internals.md#静的な累積和-prefixsums) を使える。演算が可換なら、接頭辞の集約には [`FenwickTree`](../fenwick-tree/README.md) も使え、逆元もあれば任意の区間を集約できる。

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

- $M$ は値の集合、 $\cdot$ は演算、 $e$ は単位元を表す。
- 演算は、すべての $x, y, z \in M$ について次の 2 つを満たすものとする。
  - 結合則: $(x \cdot y) \cdot z = x \cdot (y \cdot z)$
  - 単位元: $e \cdot x = x \cdot e = x$
- 添字は 0 始まり。長さ $n$ は構築後に変わらない。
- 以下では、値の置き換えを $\leftarrow$ で表す。
- **値の範囲:** 構築と更新では、照会しない区間の値も内部で計算する。連続するどの区間の値 $a_l \cdots a_{r-1}$ も、値の型で表せるものとする。整数があふれると、`fold` を呼ばなくても、Nim の `-d:release` と Rust の debug ビルドではエラーになり、Rust の release ビルドでは値が回る。

計算量は、演算・単位元の生成・値の移動を $O(1)$ とした場合の値である。

## 演算

次の演算が[用意されている](../algebra/README.md)。`i64`・`int` は例で、他の整数型などでも使える。

| Rust | Nim | $x \cdot y$ | $e$ |
|---|---|---|---|
| `Additive::<i64>::new()` | `Additive[int]()` | $x + y$ | $0$ |
| `Min::<i64>::new()` | `Min[int]()` | $\min(x, y)$ | 型の最大値 |
| `Max::<i64>::new()` | `Max[int]()` | $\max(x, y)$ | 型の最小値 |

他の演算は、自作の型で表す。たとえば、文字列の連結（ $x \cdot y$ は $x$ の後ろに $y$ をつないだもの、 $e$ は空文字列）は次のように書く。Rust では [`Monoid`](../monoid/README.md) を実装する。Nim では `identity` と `op` を定義する。Nim の型と手続きは、`solve` などの手続きの中ではなく、最上位に置く。

```rust
use competition::{Monoid, SegmentTree};

struct Concat;

impl Monoid for Concat {
    type Value = String;
    fn identity(&self) -> String {
        String::new()
    }
    fn op(&self, x: &String, y: &String) -> String {
        format!("{x}{y}")
    }
}

let a = SegmentTree::new(["a", "b", "c"].map(String::from), Concat);
assert_eq!(a.fold(1..), "bc");
```

```nim
type Concat = object

proc identity(m: Concat): string = ""
proc op(m: Concat; x, y: string): string = x & y

let a = ["a", "b", "c"].segmentTree(Concat())
doAssert a.fold(1 .. ^1) == "bc"
```

実際の問題での例は、[一点代入・区間の一次関数合成](../../examples/library_checker_point_set_range_composite.md)にある。

左にある要素は、必ず `op` の左の引数に渡す。`op` がパニックした（Nim では例外や `Defect` を送出した）後の木の状態は定めない。

## 型

```rust
pub struct SegmentTree<M: Monoid> { /* 非公開 */ }
```

```nim
type SegmentTree*[M] = object
```

- `M` は演算を表す型。以下のシグネチャでは、値の型を Rust で `M::Value`、Nim で `Value(M)` と書く。
- Rust では、演算と値の型がどちらも `Clone` なら `a.clone()` で複製できる。
- Nim の `SegmentTree` は値型なので、別の変数に代入すると木の全体が複製される。

## 構築

有限の列 `values` $= (v_0, \dots, v_{n-1})$ か長さ `n` と、演算を表す値 `m` を受け取り、木を返す。時間・空間は $O(n)$ 。

| Rust | Nim | 返す木の状態 |
|---|---|---|
| `SegmentTree::new(values, m)` | `values.segmentTree(m)` | $a_i = v_i \quad (0 \le i < n)$ |
| `SegmentTree::with_len(n, m)` | `initSegmentTree(n, m)` | $a_i = e \quad (0 \le i < n)$ |

- `values` には配列・`Vec`（Nim では `seq`）・イテレータなどを渡せる。1 回だけ先頭から読む。空でもよい。
- Rust では、`segment_tree(values, m)` と `iter.segment_tree(m)` も `new` と同じ木を返す。後者はイテレータのメソッドで、`use competition::SegmentTreeExt;` が要る。配列や `Vec` には `.into_iter()` を付けてから呼ぶ。
- `with_len`・`initSegmentTree` は、単位元を要素ごとに作る。Nim で `n` が負なら `Defect` になる。

```rust
pub fn new(values: impl IntoIterator<Item = M::Value>, monoid: M) -> Self;
pub fn with_len(n: usize, monoid: M) -> Self;

pub fn segment_tree<M: Monoid>(
    values: impl IntoIterator<Item = M::Value>,
    monoid: M,
) -> SegmentTree<M>;
fn segment_tree<M>(self, monoid: M) -> SegmentTree<M>;  // SegmentTreeExt
```

```nim
proc segmentTree*[C, M](values: C; m: M): SegmentTree[M]
proc initSegmentTree*[M](n: int; m: M): SegmentTree[M]
```

## 更新

位置と値を受け取り、木を書き換える。どの操作も $O(\log n)$ で、戻った時点ですべての読み取りと集約に反映されている。

| 操作 | Rust（必要な `use`） | Nim | 定義 | 戻り値 | 使える演算 |
|---|---|---|---|---|---|
| 代入 | `a.set(i, x)` | `a.set(i, x)` | $a_i \leftarrow x$ | なし | すべて |
| 右から演算 | `a.op_at(i, x)` | `a.opAt(i, x)` | $a_i \leftarrow a_i \cdot x$ | なし | すべて |
| 交換 | `a.swap(i, j)` | `a.swap(i, j)` | $(a_i, a_j) \leftarrow (a_j, a_i)$ | なし | すべて |
| 加算 | `a.add_at(i, x)`（`AddAtExt`） | `a.addAt(i, x)` | $a_i \leftarrow a_i + x$ | なし | `Additive` |
| 最小値で更新 | `a.chmin_at(i, x)`（`ChminAtExt`） | `a.chminAt(i, x)` | $x < a_i$ なら $a_i \leftarrow x$ | 置き換えたか | `Min` |
| 最大値で更新 | `a.chmax_at(i, x)`（`ChmaxAtExt`） | `a.chmaxAt(i, x)` | $x > a_i$ なら $a_i \leftarrow x$ | 置き換えたか | `Max` |

- **前提:** $0 \le i < n$ （交換では $0 \le j < n$ も）。範囲外なら、何も変更せずに Rust ではパニックし、Nim では `Defect` になる。
- 「置き換えたか」は `bool` で、同じ値なら置き換えずに `false` を返す。戻り値は捨ててよい。
- `a[i] = x` や `a[i] += x` とは書けない。現在の値から計算して代入するときは、Rust では `a.set(i, f(&a[i]))`、Nim では `a.set(i, f(a[i]))` と書く。

```rust
pub fn set(&mut self, i: usize, x: M::Value);
pub fn op_at(&mut self, i: usize, x: M::Value);
pub fn swap(&mut self, i: usize, j: usize);
fn add_at(&mut self, i: usize, x: M::Value);            // AddAtExt
fn chmin_at(&mut self, i: usize, x: M::Value) -> bool;  // ChminAtExt
fn chmax_at(&mut self, i: usize, x: M::Value) -> bool;  // ChmaxAtExt
```

```nim
proc set*[M](a: var SegmentTree[M]; i: int; x: sink Value(M))
proc opAt*[M](a: var SegmentTree[M]; i: int; x: Value(M))
proc swap*[M](a: var SegmentTree[M]; i, j: int)
proc addAt*[T](a: var SegmentTree[Additive[T]]; i: int; delta: T)
proc chminAt*[T](a: var SegmentTree[Min[T]]; i: int; x: T): bool {.discardable.}
proc chmaxAt*[T](a: var SegmentTree[Max[T]]; i: int; x: T): bool {.discardable.}
```

## 区間の集約

半開区間 $[l, r)$ を受け取り、その区間の値を左から順に演算した値を返す。

| 操作 | Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 区間 | `a.fold(l..r)` | `a.fold(l ..< r)` | $a_l \cdot a_{l+1} \cdots a_{r-1}$ | $O(\log n)$ |
| 全体 | `a.fold_all()` | `a.foldAll` | $a_0 \cdot a_1 \cdots a_{n-1}$ | $O(1)$ |

- **前提:** $0 \le l \le r \le n$ 。満たさなければ、Rust ではパニックし、Nim では `Defect` になる。Rust の `..=usize::MAX` のように、半開区間に直すと添字があふれる範囲でもパニックする（[`FoldExt` の契約](../fold/internals.md#契約)）。
- **空の区間:** $l = r$ なら $e$ を返す。列が空のとき（ $n = 0$ ）の全体の集約も $e$ になる。
- **範囲の書き方:** Rust では `..`・`l..`・`..r`・`l..=r` なども使える。Nim では、両端を含む `l .. r`、末尾までの `l .. ^1`、全体を表す引数なしの `a.fold`（ $O(\log n)$ ）も使える。
- 全体の集約は、値を複製せずに、Rust では参照、Nim では `lent`（借用）で返す。

```rust
pub fn fold(&self, range: impl RangeBounds<usize>) -> M::Value;
pub fn fold_all(&self) -> &M::Value;
```

```nim
proc fold*[M, A, B](a: SegmentTree[M]; range: HSlice[A, B]): Value(M)
proc fold*[M](a: SegmentTree[M]): Value(M)
proc foldAll*[M](a: SegmentTree[M]): lent Value(M)
```

## 読み取り

| 操作 | Rust（必要な `use`） | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 1 要素 | `a[i]` | `a[i]` | $a_i$ | $O(1)$ |
| 範囲外かもしれない 1 要素 | `a.lookup(&i)`（`LookupExt`） | `a.lookup(i)` | $0 \le i < n$ なら $a_i$ 、そうでなければ「なし」 | $O(1)$ |
| 添字の判定 | `a.has_key(&i)`（`HasKeyExt`） | `a.hasKey(i)` | $0 \le i < n$ かどうか | $O(1)$ |
| 列の全体 | `a.as_slice()` | `a.values` | $(a_0, \dots, a_{n-1})$ | $O(1)$ |
| 添字と値の列挙 | `a.entries()`（`EntriesExt`） | `a.entries` | $(0, a_0), \dots, (n-1, a_{n-1})$ をこの順に返すイテレータ | 全体で $O(n)$ |
| 長さ | `a.len()` | `a.len` | $n$ | $O(1)$ |
| 空かどうか | `a.is_empty()` | `a.isEmpty` | $n = 0$ かどうか | $O(1)$ |

- `a[i]` は $0 \le i < n$ を前提とする。範囲外なら、Rust ではパニックし、Nim では `Defect` になる（Nim の `-d:danger` では検査しない）。Nim でも `a[^1]` とは書けない。
- `lookup` は、Rust では参照を `Some` に、Nim では値の複製を `some` に入れて返す。「なし」は Rust の `None`、Nim の `none` 。
- `as_slice`・`values` は長さ $n$ で、内部で使う余分な要素を含まない。Nim の `a.values` を変数で受けると、列の全体が複製される。
- Nim の `a.entries` は[遅延イテレータ](../lazy-iterator/README.md)で、`for` で回すか、続けて `map` などを呼ぶ。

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
proc `[]`*[M](a: SegmentTree[M]; i: int): lent Value(M)
proc lookup*[M](a: SegmentTree[M]; i: int): Option[Value(M)]
proc hasKey*[M](a: SegmentTree[M]; i: int): bool
proc values*[M](a: SegmentTree[M]): lent seq[Value(M)]
template entries*[M](a: SegmentTree[M]): untyped
proc len*[M](a: SegmentTree[M]): int
proc isEmpty*[M](a: SegmentTree[M]): bool
```
