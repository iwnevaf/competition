# コレクションの共通操作

`Vec`・`HashMap`・`BTreeSet`・[セグメント木](../segment-tree/README.md)など、いろいろなデータ構造の一点の読み書きを、同じ名前で呼べるようにする。データ構造を差し替えても、`solve` の操作の行を変えずに済む。

**使い分け:** 区間の集約は [`fold`](../fold/README.md) にある。普通の変数を小さい（大きい）値で更新するなら [`chmin`・`chmax`](../chmin-chmax/README.md) を使う。

- ソース: [Rust](../../../src/collection.rs) · [Nim](../../../nim/src/competition/collection.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [代入・加算・上限の適用](../../examples/collection_updates.md) | `set`・`add_at`・`chmin_at`・`lookup` |
| [出席人数](../../examples/set_membership.md) | `set`・`len` |
| [在庫数の上書き](../../examples/set_counts.md) | `set` |
| [連想配列](../../examples/library_checker_associative_array.md) | `set`・`lookup` |

```rust
use competition::{AddAtExt, ChminAtExt, SetExt};
use std::collections::HashMap;

let mut a = vec![3, 1, 4];
a.set(0, 9);
a.add_at(1, 10);
a.chmin_at(2, 2);
assert_eq!(a, [9, 11, 2]);

let mut t = HashMap::<&str, i32>::new();
t.add_at("x", 5); // なければ登録する
t.add_at("x", 1);
assert_eq!(t["x"], 6);
```

```nim
import competition
import std/tables

var a = @[3, 1, 4]
a.set(0, 9)
a.addAt(1, 10)
a.chminAt(2, 2)
doAssert a == @[9, 11, 2]

var t: Table[string, int]
t.addAt("x", 5) # なければ登録する
t.addAt("x", 1)
doAssert t["x"] == 6
```

## 状態

コレクション `a` は、登録されているキーの集合 $K$ と、キー $k \in K$ ごとの値 $a[k]$ を表す。登録数を $n = \lvert K \rvert$ とする。

| 種類 | Rust | Nim | キー $k$ | 値 $a[k]$ |
|---|---|---|---|---|
| 列 | `Vec<T>`・`[T]` | `seq[T]`・配列 | 添字。 $K = \lbrace 0, \dots, n - 1 \rbrace$ | 要素 |
| 表 | `HashMap<K, V>`・`BTreeMap<K, V>` | `Table[K, V]`・[`SortedTable[K, V]`](../sorted-table/README.md) | キー | 値 |
| 集合 | `HashSet<K>`・`BTreeSet<K>` | `HashSet[K]`・[`SortedSet[K]`](../sorted-table/README.md) | 要素 | 常に真 |
| [回数表](../count-table/README.md) | `CountTable<K>` | `SortedCountTable[K]` | 数えた値 | 1 以上の回数 |
| 区間を集約する列 | [`PrefixSums`](../prefix-sums/README.md)・[`SegmentTree`](../segment-tree/README.md)・[`FenwickTree`](../fenwick-tree/README.md) | 同じ | 添字 | 要素 |

- 以下では、値の置き換えを $\leftarrow$ で表す。
- 列では、登録されていないキー（範囲外の添字）への更新は、何も変えずに Rust ではパニックし、Nim では `Defect` になる。
- 表・集合・回数表では、登録されていないキーへの更新で、キーが登録される。

使える操作は、種類ごとに次のとおり。区間を集約する列で使える操作は、それぞれの文書にある。

| 操作 | `Vec`・`seq` | スライス・配列 | 表 | 集合 | 回数表 |
|---|:---:|:---:|:---:|:---:|:---:|
| `len`・`is_empty`・`has_key`・`lookup`・`entries`・`set` | ○ | ○ | ○ | ○ | ○ |
| `add_at` | ○ | ○ | ○ | — | ○ |
| `chmin_at`・`chmax_at` | ○ | ○ | ○ | — | — |
| `swap` | ○ | ○ | — | — | — |
| `insert_if_absent`・`erase` | — | — | ○ | ○ | ○ |
| `clear` | ○ | — | ○ | ○ | ○ |
| `insert_at`・`remove_at`・`push`・`pop` | ○ | — | — | — | — |

一点の操作の計算量は、列で $O(1)$ 、ハッシュ表（`HashMap`・`HashSet`・`Table`）で期待償却 $O(1)$ 、キーの順に並ぶ表・集合と回数表で $O(\log n)$ である。異なるものは、操作ごとに書く。

**呼び出し方:** Rust では、操作ごとのトレイトを `use` してメソッドで呼ぶ。`use competition::*;` なら、すべてのトレイトが入る。`collection::set(&mut a, k, v)` のように、同名の自由関数も使える。固定長配列は、メソッドならそのまま呼べる。自由関数や、型を限定しない関数には `&mut a[..]` のようにスライスにして渡す（部分スライスの添字は、切り出した先頭から数える）。Nim では `import competition` だけで使える。

## 読み取り

| 操作 | Rust | Nim | 返す値 | `use` するトレイト |
|---|---|---|---|---|
| 登録数 | `a.len()` | `a.len` | $n$ | `LenExt` |
| 空か | `a.is_empty()` | `a.isEmpty` | $n = 0$ か | `IsEmptyExt` |
| 登録済みか | `a.has_key(&k)` | `a.hasKey(k)` | $k \in K$ か。列では、添字が範囲内か | `HasKeyExt` |
| 値 | `a.lookup(&k)` | `a.lookup(k)` | $k \in K$ なら $a[k]$ を `Some`・`some` で返す。なければ `None`・`none` | `LookupExt` |
| すべて | `a.entries()` | `a.entries` | $(k, a[k])$ をすべて返すイテレータ。ハッシュ表では順不同、他はキーの昇順 | `EntriesExt` |

- **Nim:** `entries` は元の変数を参照する。[走査し終えるまで、追加・削除・`clear` をしない](../lazy-iterator/README.md#守ること)。
- `len`・`is_empty` は $O(1)$ 。`entries` の走査は全体で $O(n)$ （ハッシュ表では、確保している容量に比例する）。
- `lookup` は、Rust では値への参照を、Nim では値の複製を返す。登録がないときの値を決めて読むには、Rust では `a.lookup(&k).copied().unwrap_or(0)`、Nim では `a.lookup(k).get(0)` と書く。
- 標準の型に同じ名前のメソッド（`Vec::len` など）があれば、`use` しなくてもそれが呼ばれ、結果は同じになる。

```rust
fn len(&self) -> usize;
fn is_empty(&self) -> bool;
fn has_key(&self, key: &Self::Key) -> bool;
fn lookup(&self, key: &Self::Key) -> Option<&Self::Value>;
fn entries(&self) -> impl Iterator<Item = (Self::KeyRef<'_>, &Self::Value)> + '_;
```

```nim
# seq・配列の場合。表と集合では i: int が key: K になる
proc isEmpty*[T](a: openArray[T]): bool
proc hasKey*[T](a: openArray[T]; i: int): bool
proc lookup*[T](a: openArray[T]; i: int): Option[T]
template entries*[T](a: seq[T]): untyped               # 遅延イテレータ
```

## 値の更新

| 操作 | Rust | Nim | 状態の変化 | 返す値 | `use` するトレイト |
|---|---|---|---|---|---|
| 代入 | `a.set(k, v)` | `a.set(k, v)` | $a[k] \leftarrow v$ | なし | `SetExt` |
| 加算 | `a.add_at(k, d)` | `a.addAt(k, d)` | $a[k] \leftarrow a[k] + d$ | なし | `AddAtExt` |
| 小さければ更新 | `a.chmin_at(k, v)` | `a.chminAt(k, v)` | $v < a[k]$ なら $a[k] \leftarrow v$ | 更新したか | `ChminAtExt` |
| 大きければ更新 | `a.chmax_at(k, v)` | `a.chmaxAt(k, v)` | $v > a[k]$ なら $a[k] \leftarrow v$ | 更新したか | `ChmaxAtExt` |
| 交換 | `a.swap(i, j)` | `a.swap(i, j)` | $(a[i], a[j]) \leftarrow (a[j], a[i])$ | なし | `SwapExt` |

$k \notin K$ のときは、種類によって次のように動く。

- **表:** `set` は $v$ を、`add_at` は $d$ を、`chmin_at`・`chmax_at` は $v$ をそのまま登録する。 `chmin_at`・`chmax_at` は真を返す。 $0$ や偽も登録される。
- **集合:** `set(k, true)` は $k$ を加え、`set(k, false)` は $k$ を取り除く。
- **回数表:** 回数を $0$ とみなす。回数が $0$ になる代入ではキーが消え、 $0$ の加算では何も起きない。

このため、代入した後でも登録されているとは限らない。`Vec<bool>` と集合を差し替えても同じ結果にするには、`a.lookup(&k).copied().unwrap_or(false)` のように、登録がないときの値を決めて読む。

- `chmin_at`・`chmax_at` は、等しい値や比較できない値（`NaN`）では更新しない。Nim では、戻り値を使わなくてもよい。
- 登録済みのキーへの更新では、キー本体は元のものを残す。
- **Rust:** `collection::set(&mut a, i, a[i] + 1)` は借用が競合してコンパイルできない。`a.set(i, a[i] + 1)` と書く。変数の交換 `std::mem::swap(&mut x, &mut y)` と混同しないように、自由関数は `collection::swap` のように `collection::` を付けて呼ぶ。

```rust
fn set(&mut self, key: Self::Key, value: Self::Value);
fn add_at(&mut self, key: Self::Key, delta: Self::Value);
fn chmin_at(&mut self, key: Self::Key, value: Self::Value) -> bool;
fn chmax_at(&mut self, key: Self::Key, value: Self::Value) -> bool;
fn swap(&mut self, i: usize, j: usize);
```

```nim
# seq・配列の場合。表では i: int が key: sink K になる
proc set*[T](a: var openArray[T]; i: int; val: sink T)
proc addAt*[T](a: var openArray[T]; i: int; delta: sink T)
proc chminAt*[T](a: var openArray[T]; i: int; val: sink T): bool {.discardable.}
proc chmaxAt*[T](a: var openArray[T]; i: int; val: sink T): bool {.discardable.}
proc swap*[T](a: var openArray[T]; i, j: int)
```

## キーの追加と削除

| 操作 | Rust | Nim | 状態の変化 | 返す値 | `use` するトレイト |
|---|---|---|---|---|---|
| なければ登録 | `a.insert_if_absent(k, v)` | `a.insertIfAbsent(k, v)` | $k \notin K$ なら `set(k, v)` と同じ | 新しく登録したか | `InsertIfAbsentExt` |
| 削除 | `a.erase(&k)` | `a.erase(k)` | $K$ から $k$ を除く | 除く前の $a[k]$ を `Some`・`some` で返す。なければ `None`・`none` | `EraseExt` |
| 全削除 | `a.clear()` | `a.clear` | $K$ を空にする | なし | `ClearExt` |

- 集合の `insert_if_absent(k, false)` と、回数表の `insert_if_absent(k, 0)` は、何も登録せず偽を返す。
- 回数表の `erase` は、そのキーを全件消して、消す前の回数を返す。1 件だけ減らすには `remove` を使う。
- `clear` は $O(n)$ （ハッシュ表では容量に比例する）。
- **Nim:** `insertIfAbsent` と `erase` の戻り値は使わなくてもよい。

```rust
fn insert_if_absent(&mut self, key: Self::Key, value: Self::Value) -> bool;
fn erase(&mut self, key: &Self::Key) -> Option<Self::Value>;
fn clear(&mut self);
```

```nim
# 表の場合。集合では値の型が bool になる。clear は、表と集合では標準のものを使う
proc insertIfAbsent*[K, V](t: var Table[K, V]; key: sink K; val: sink V): bool {.discardable.}
proc erase*[K, V](t: var Table[K, V]; key: K): Option[V] {.discardable.}
proc clear*[T](a: var seq[T])
```

## 列の伸縮

`Vec`・`seq` だけで使える。

| 操作 | Rust | Nim | 状態の変化 | 返す値 | 計算量 | `use` するトレイト |
|---|---|---|---|---|---|---|
| 末尾に追加 | `a.push(v)` | `a.add(v)`（標準） | 末尾に $v$ を加える | なし | 償却 $O(1)$ | `PushExt` |
| 末尾を取り出す | `a.pop()` | `a.pop`（標準） | 末尾の要素を除く | 除いた値。空なら、Rust では `None`、Nim では `Defect` | $O(1)$ | `PopExt` |
| 途中に挿入 | `a.insert_at(i, v)` | `a.insertAt(i, v)` | 位置 $i$ に $v$ を入れ、 $i$ 以降を 1 つ右にずらす | なし | $O(n)$ | `InsertAtExt` |
| 途中を削除 | `a.remove_at(i)` | `a.removeAt(i)` | 位置 $i$ を除き、後ろを 1 つ左に詰める | 除いた値 | $O(n)$ | `RemoveAtExt` |

`insert_at` は $0 \le i \le n$ 、`remove_at` は $0 \le i < n$ でなければ、何も変えずに Rust ではパニックし、Nim では `Defect` になる。Nim の `removeAt` の戻り値は使わなくてもよい。

```rust
fn push(&mut self, value: Self::Value);
fn pop(&mut self) -> Option<Self::Value>;
fn insert_at(&mut self, index: usize, value: Self::Value);
fn remove_at(&mut self, index: usize) -> Self::Value;
```

```nim
proc insertAt*[T](a: var seq[T]; i: int; val: sink T)
proc removeAt*[T](a: var seq[T]; i: int): T {.discardable.}
```

## 型を限定しない関数

複数のデータ構造に使える関数を、使う操作だけを条件にして書ける。

```rust
use competition::{LookupExt, SetExt};
use std::collections::HashMap;

fn double<C: SetExt<Key = usize, Value = i64> + LookupExt>(a: &mut C, k: usize) {
    let v = a.lookup(&k).copied().unwrap_or(0);
    a.set(k, v * 2);
}

let (mut a, mut t) = (vec![1, 2], HashMap::from([(1, 2)]));
double(&mut a, 1);
double(&mut t, 1);
assert_eq!((a[1], t[&1]), (4, 4));
```

```nim
import competition
import std/tables

proc double(a: var auto; k: int) =
  a.set(k, a.lookup(k).get(0) * 2)

var a = @[1, 2]
var t = {1: 2}.toTable
a.double(1)
t.double(1)
doAssert (a[1], t[1]) == (4, 4)
```
