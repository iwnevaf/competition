# カウントテーブル

値ごとの出現回数を数える。任意の値をキーにできる表（Rust では `CountTable`、Nim では `SortedCountTable`）と、 $0$ 以上 $m$ 未満の整数を配列で数える関数を用意する。

**使い分け:** 値が $0$ 以上 $m$ 未満と分かっていて $m$ が小さいなら、配列で数える `count_table_dense` が速い。最頻値やキーの昇順の走査が要る場合や、値の範囲が大きい場合は表を使う。窓の移動のように非常に多く更新する場合は、[座標圧縮](../coordinate-compression/README.md)で順位に直してから配列で数える。

- ソース: [Rust](../../../src/count_table.rs) · [Nim](../../../nim/src/competition/count_table.nim)
- 内部: [トレイト、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [区間に現れる値の種類数](../../examples/library_checker_static_range_count_distinct.md) | `count_table` |
| [在庫数の上書き](../../examples/set_counts.md) | `set`・`total`・`distinct` |

```rust
use competition::{CountTable, count_table, count_table_dense};

let mut t: CountTable<i32> = count_table([5, 1, 5, 3]);
assert_eq!(t.count(&5), 2);
assert_eq!(t.mode(), Some((&5, 2)));
t.remove(&1);
assert_eq!(t.distinct(), 2);

assert_eq!(count_table_dense([0, 2, 2, 1], 3), [1, 1, 2]);
```

```nim
import competition

var t = [5, 1, 5, 3].countTable
doAssert t.count(5) == 2
doAssert t.mode == some((5, 2))
t.remove(1)
doAssert t.distinct == 2

doAssert [0, 2, 2, 1].countTableDense(3) == @[1, 1, 2]
```

## 状態

表 `t` は、キーごとの出現回数を表す。キーの集合を $K$ とすると、

$$
t : K \to \lbrace 0, 1, 2, \dots \rbrace
$$

- $t(x)$ は $x$ の出現回数で、含まれないキーでは $0$ とする。回数が $0$ のキーは、表に残らない。
- 回数が 1 以上のキーの個数を $d$ 、回数の合計を $s = \sum_x t(x)$ とする。 $s$ は整数型に収まるものとする。
- キーには大小の順序が要る。走査はキーの昇順になる。
- 以下では、値の置き換えを $\leftarrow$ で表す。

計算量は、キーの比較を $O(1)$ とした場合の値である。

## 構築

| 操作 | Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 列を数える | `count_table(v)`、`v.into_iter().count_table()`、`v.into_iter().collect()` | `v.countTable` | $t(x) = \lvert \lbrace i \mid v_i = x \rbrace \rvert$ | $O(n \log d)$ |
| 空の表 | `CountTable::new()` | `initSortedCountTable[K]()` | すべての $x$ で $t(x) = 0$ | $O(1)$ |
| 配列で数える | `count_table_dense(v, m)`、`v.into_iter().count_table_dense(m)` | `v.countTableDense(m)` | 長さ $m$ の列 $w$ 。 $w_x = \lvert \lbrace i \mid v_i = x \rbrace \rvert$ | $O(n + m)$ |

- $n$ は列 $v$ の長さとする。
- `count_table_dense` は、 $0 \le v_i < m$ でない値があると、Rust ではパニックし、Nim では `Defect` になる。返すのは普通の `Vec`・`seq` なので、その後の更新は `w[x] += 1` と書く。Nim で $m$ が負なら `Defect` になる。
- **Rust:** メソッドの形で呼ぶには `use competition::CountTableExt;` が要る。
- **Nim:** 型の名前は、標準ライブラリの `CountTable` と区別するため `SortedCountTable` とする。

```rust
pub struct CountTable<K> { /* 非公開 */ }
pub fn new() -> Self;
pub fn count_table<K: Ord>(values: impl IntoIterator<Item = K>) -> CountTable<K>;
pub fn count_table_dense(values: impl IntoIterator<Item = usize>, size: usize) -> Vec<usize>;

fn count_table(self) -> CountTable<Self::Item>;     // CountTableExt
fn count_table_dense(self, size: usize) -> Vec<usize>;  // CountTableExt
```

```nim
type SortedCountTable*[K] = object
proc initSortedCountTable*[K](): SortedCountTable[K]
proc countTable*[C](values: C): auto                   # SortedCountTable[K]
proc countTableDense*[C](values: C; size: int): seq[int]
```

## 更新

| 操作 | Rust | Nim | 状態の変化 | 返す値 |
|---|---|---|---|---|
| 1 増やす | `t.add(x)` | `t.add(x)` | $t(x) \leftarrow t(x) + 1$ | なし |
| $k$ 増やす | `t.add_many(x, k)` | `t.addMany(x, k)` | $t(x) \leftarrow t(x) + k$ | なし |
| 1 減らす | `t.remove(&x)` | `t.remove(x)` | $t(x) > 0$ なら $t(x) \leftarrow t(x) - 1$ | 減らせたか |
| 回数を置き換える | `t.set(x, k)` | `t.set(x, k)` | $t(x) \leftarrow k$ | なし |
| なければ登録 | `t.insert_if_absent(x, k)` | `t.insertIfAbsent(x, k)` | $t(x) = 0$ かつ $k > 0$ なら $t(x) \leftarrow k$ | 登録したか |
| 全件を消す | `t.erase(&x)` | `t.erase(x)` | $t(x) \leftarrow 0$ | 変化前の $t(x)$ 。 $0$ だったなら `None`・`none` |
| 空にする | `t.clear()` | `t.clear` | すべての $x$ で $t(x) \leftarrow 0$ | なし |

- `clear` は $O(d)$ 、それ以外は $O(\log d)$ 。
- $k = 0$ の `add_many` は何もしない。
- **Rust:** `set`・`insert_if_absent`・`erase`・`clear` には、それぞれ `use competition::SetExt;`・`InsertIfAbsentExt`・`EraseExt`・`ClearExt` が要る。列をまとめて足すには `t.extend(v)` を使う。`add_at`（`use competition::AddAtExt;`）は `add_many` と同じ。
- **Nim:** 負の $k$ は `Defect` になる。`remove`・`insertIfAbsent`・`erase` の戻り値は使わなくてもよい。`addAt` は `addMany` と同じ。

```rust
pub fn add(&mut self, key: K);
pub fn add_many(&mut self, key: K, times: usize);
pub fn remove<Q>(&mut self, key: &Q) -> bool
where
    K: Borrow<Q>,
    Q: Ord + ?Sized;

fn set(&mut self, key: K, value: usize);                        // SetExt
fn insert_if_absent(&mut self, key: K, value: usize) -> bool;   // InsertIfAbsentExt
fn erase(&mut self, key: &K) -> Option<usize>;                  // EraseExt
fn clear(&mut self);                                            // ClearExt
```

```nim
proc add*[K](t: var SortedCountTable[K]; key: sink K)
proc addMany*[K](t: var SortedCountTable[K]; key: sink K; times: int)
proc remove*[K](t: var SortedCountTable[K]; key: K): bool
proc set*[K](t: var SortedCountTable[K]; key: sink K; times: int)
proc insertIfAbsent*[K](t: var SortedCountTable[K]; key: sink K; times: int): bool
proc erase*[K](t: var SortedCountTable[K]; key: K): Option[int]
proc clear*[K](t: var SortedCountTable[K])
```

## 照会

| 操作 | Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 回数 | `t.count(&x)` | `t.count(x)` | $t(x)$ | $O(\log d)$ |
| 回数（ないことを区別） | `t.lookup(&x)` | `t.lookup(x)` | $t(x) > 0$ なら `Some`・`some`、なければ `None`・`none` | $O(\log d)$ |
| 含むか | `t.has_key(&x)` | `t.hasKey(x)` | $t(x) > 0$ か | $O(\log d)$ |
| 合計 | `t.total()` | `t.total` | $s$ | $O(1)$ |
| 種類数 | `t.distinct()`、`t.len()` | `t.distinct`、`t.len` | $d$ | $O(1)$ |
| 空か | `t.is_empty()` | `t.isEmpty` | $d = 0$ か | $O(1)$ |
| 最頻値 | `t.mode()` | `t.mode` | $t(x)$ が最大のキー $x$ と $t(x)$ の組。同数なら最小の $x$ 。空なら `None`・`none` | $O(d)$ |
| 走査 | `t.iter()` | `t.iter` | $(x, t(x))$ を $x$ の昇順に。 $t(x) > 0$ のものだけ | 全体で $O(d)$ |

- `t.entries()`（Rust では `use competition::EntriesExt;`、Nim では `t.entries`）は、`iter` と同じ組を同じ順に返す。Rust の `iter` は回数を値で、`entries` は回数も参照で返す。
- `==` は、すべてのキーの回数が等しいかを返す。作った順序にはよらない。
- **Rust:** `lookup`・`has_key`・`len` には、それぞれ `use competition::LookupExt;`・`HasKeyExt`・`LenExt` が要る。`for (x, k) in t` と書くと、キーを所有して昇順に走査する。`String` のキーは `t.count("a")`・`t.remove("a")` のように `&str` で引ける（`lookup`・`has_key`・`erase` は `&String` で渡す）。
- **Nim:** `t.iter` は `rev` で降順にも走査できる。`iter`・`entries` を[走査し終えるまで、表を変更しない](../lazy-iterator/README.md#守ること)。`$` と `hash` も使える。

```rust
pub fn count<Q>(&self, key: &Q) -> usize
where
    K: Borrow<Q>,
    Q: Ord + ?Sized;
pub fn total(&self) -> usize;
pub fn distinct(&self) -> usize;
pub fn is_empty(&self) -> bool;
pub fn mode(&self) -> Option<(&K, usize)>;
pub fn iter(&self) -> impl Iterator<Item = (&K, usize)>;

fn lookup(&self, key: &K) -> Option<&usize>;                // LookupExt
fn has_key(&self, key: &K) -> bool;                         // HasKeyExt
fn len(&self) -> usize;                                     // LenExt
fn entries(&self) -> impl Iterator<Item = (&K, &usize)>;    // EntriesExt
```

```nim
proc count*[K](t: SortedCountTable[K]; key: K): int
proc lookup*[K](t: SortedCountTable[K]; key: K): Option[int]
proc hasKey*[K](t: SortedCountTable[K]; key: K): bool
proc total*[K](t: SortedCountTable[K]): int
proc `distinct`*[K](t: SortedCountTable[K]): int
proc len*[K](t: SortedCountTable[K]): int
proc isEmpty*[K](t: SortedCountTable[K]): bool
proc mode*[K](t: SortedCountTable[K]): Option[(K, int)]
template iter*[K](t: SortedCountTable[K]): untyped     # (K, int) の遅延イテレータ
```
