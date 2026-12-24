# 順序付きの表と集合（SortedTable・SortedSet）

キーの昇順に並ぶ連想配列 `SortedTable[K, V]` と集合 `SortedSet[K]`。登録・検索・削除に加えて、「 $x$ 以上で最小のキー」や範囲の走査を $O(\log n)$ で行う。Nim だけに用意する。Rust には同じ役割の標準の `BTreeMap`・`BTreeSet` がある。

**使い分け:** 順序が要らないなら標準の `Table`・`HashSet` を使う。出現回数を数えるなら [`SortedCountTable`](../count-table/README.md)、最小値を取り出すだけなら標準の `HeapQueue` を使う。標準の `OrderedTable` は挿入した順に並ぶので、代わりにならない。

- ソース: [Nim](../../../nim/src/competition/sorted_table.nim)
- 内部: [正しさ、設計の判断、検証](internals.md)

```nim
import competition

var t = initSortedTable[int, string]()
t.set(10, "a")
t.set(20, "b")
t.set(30, "c")
doAssert t.rangeFrom(15).first == some((20, "b"))      # 15 以上で最小
doAssert t.rangeThrough(15).rev.first == some((10, "a")) # 15 以下で最大
doAssert t.range(10, 30).map((k, _) => k).collect == @[10, 20]
```

## 状態

表 `t` は、キー $k$ と値 $v$ の組を、キーの昇順に並べた列を表す。

$$
t = ((k_0, v_0), (k_1, v_1), \dots, (k_{n-1}, v_{n-1})), \qquad k_0 < k_1 < \dots < k_{n-1}
$$

- キー $k$ の値を $t(k)$ と書く。同じキーは 1 つしか持たない。
- 集合 `s`（`SortedSet[K]`）は、値のない表 $s = (k_0, \dots, k_{n-1})$ を表す。
- キーの順序は `<` で決める。`a < b` でも `b < a` でもないキーは、同じとみなす。
- どちらも値型で、代入すると複製される。`var t: SortedTable[K, V]` と宣言しただけの値も、空の表として使える。

## 構築

| 操作 | 書き方 | 返す値 | 計算量 |
|---|---|---|---|
| 空の表・集合 | `initSortedTable[K, V]()`・`initSortedSet[K]()` | 空の表・集合 | $O(1)$ |
| 列から | `it.collect(SortedTable)`・`it.collect(SortedSet)` | イテレータ `it` の要素を入れたもの。表の要素は `(キー, 値)` の組で、同じキーは後の値が残る | $O(n \log n)$ |

```nim
type SortedTable*[K, V] = object
type SortedSet*[K] = object
proc initSortedTable*[K, V](): SortedTable[K, V]
proc initSortedSet*[K](): SortedSet[K]
proc collect*[X: Iter](it: X; C: typedesc[SortedTable]): auto
proc collect*[X: Iter](it: X; C: typedesc[SortedSet]): SortedSet[IterItem(X)]
```

## 更新

| 操作 | 書き方 | 状態の変化 | 返す値 |
|---|---|---|---|
| 登録・置き換え | `t.set(k, v)` | $t(k) \leftarrow v$ 。キーがなければ登録する | なし |
| 値の書き換え | `t[k] += 1` など | $t(k)$ をその場で変える。キーがなければ `Defect` | |
| なければ登録 | `t.insertIfAbsent(k, v)` | キーがないときだけ $t(k) \leftarrow v$ | 登録したか |
| 加算 | `t.addAt(k, d)` | $t(k) \leftarrow t(k) + d$ 。キーがなければ $d$ を登録する | なし |
| 小さければ更新 | `t.chminAt(k, v)` | $v < t(k)$ か、キーがなければ $t(k) \leftarrow v$ | 更新したか |
| 大きければ更新 | `t.chmaxAt(k, v)` | $v > t(k)$ か、キーがなければ $t(k) \leftarrow v$ | 更新したか |
| 削除 | `t.erase(k)` | キー $k$ を消す | 消す前の値の `some`。なければ `none` |
| 最小・最大の取り出し | `t.popFirst`・`t.popLast` | 最小・最大のキーを消す | 消した `(キー, 値)` の `some`。空なら `none` |
| 空にする | `t.clear` | すべて消す | なし |
| 集合への追加・削除 | `s.set(k, true)`・`s.set(k, false)` | $k$ を含む・含まないようにする | なし |

- `clear` は $O(n)$ 、それ以外は $O(\log n)$ 。戻り値は使わなくてもよい。
- `t[k] = v` では登録できない。登録には `set` を使う。
- 集合では、`insertIfAbsent(k, true)` が追加、`erase(k)` が削除で、`erase` は含まれていれば `some(true)` を返す。`popFirst`・`popLast` は要素の `some` を返す。`addAt`・`chminAt`・`chmaxAt` はない。

```nim
proc set*[K, V](t: var SortedTable[K, V]; key: sink K; val: sink V)
proc `[]`*[K, V](t: var SortedTable[K, V]; key: K): var V
proc insertIfAbsent*[K, V](t: var SortedTable[K, V]; key: sink K; val: sink V): bool
proc addAt*[K, V](t: var SortedTable[K, V]; key: sink K; delta: sink V)
proc chminAt*[K, V](t: var SortedTable[K, V]; key: sink K; val: sink V): bool
proc chmaxAt*[K, V](t: var SortedTable[K, V]; key: sink K; val: sink V): bool
proc erase*[K, V](t: var SortedTable[K, V]; key: K): Option[V]
proc popFirst*[K, V](t: var SortedTable[K, V]): Option[(K, V)]
proc popLast*[K, V](t: var SortedTable[K, V]): Option[(K, V)]
proc clear*[K, V](t: var SortedTable[K, V])

proc set*[K](s: var SortedSet[K]; key: sink K; val: bool)
proc insertIfAbsent*[K](s: var SortedSet[K]; key: sink K; val: bool): bool
proc erase*[K](s: var SortedSet[K]; key: K): Option[bool]
proc popFirst*[K](s: var SortedSet[K]): Option[K]
proc popLast*[K](s: var SortedSet[K]): Option[K]
proc clear*[K](s: var SortedSet[K])
```

## 照会

| 操作 | 書き方 | 返す値 | 計算量 |
|---|---|---|---|
| 個数・空か | `t.len`・`t.isEmpty` | $n$ ・ $n = 0$ か | $O(1)$ |
| 含むか | `t.hasKey(k)` | キー $k$ があるか | $O(\log n)$ |
| 値 | `t[k]` | $t(k)$ 。複製しない。なければ `Defect` | $O(\log n)$ |
| 値（ないことを区別） | `t.lookup(k)` | $t(k)$ の複製の `some`。なければ `none` | $O(\log n)$ |
| 最小・最大 | `t.first`・`t.last` | $(k_0, v_0)$ ・ $(k_{n-1}, v_{n-1})$ の `some`。空なら `none` | $O(1)$ |

`==`・`hash`・`$` も使える。`==` は、作り方によらず、登録した組がすべて等しいかを返す（ $O(n)$ ）。集合では、`first`・`last` は要素の `some` を、`lookup(k)` は含まれていれば `some(true)` を返す。

```nim
proc len*[K, V](t: SortedTable[K, V]): int
proc isEmpty*[K, V](t: SortedTable[K, V]): bool
proc hasKey*[K, V](t: SortedTable[K, V]; key: K): bool
proc `[]`*[K, V](t: SortedTable[K, V]; key: K): lent V
proc lookup*[K, V](t: SortedTable[K, V]; key: K): Option[V]
proc first*[K, V](t: SortedTable[K, V]): Option[(K, V)]
proc last*[K, V](t: SortedTable[K, V]): Option[(K, V)]

proc first*[K](s: SortedSet[K]): Option[K]
proc last*[K](s: SortedSet[K]): Option[K]
# len・isEmpty・hasKey・lookup は集合にもある
```

## 走査

どれも、`(キー, 値)` をキーの昇順に返す[遅延イテレータ](../lazy-iterator/README.md)である。集合では要素を返す。

| 操作 | 書き方 | 対象のキー |
|---|---|---|
| 全体 | `t.iter` | すべて |
| 範囲 | `t.range(l, r)` | $l \le k < r$ 。 $l > r$ なら `Defect` |
| 以上 | `t.rangeFrom(l)` | $l \le k$ |
| 未満 | `t.rangeUntil(r)` | $k < r$ |
| 以下 | `t.rangeThrough(r)` | $k \le r$ |

- `iter` を作るのは $O(1)$ 、`range` 系を作るのは $O(\log n)$ 。走査は 1 要素あたり償却 $O(1)$ 。
- `rev` を付けると降順になる。 $x$ 以上で最小は `t.rangeFrom(x).first`、 $x$ 以下で最大は `t.rangeThrough(x).rev.first` と書く。
- 走査が終わるまで `t` を変更しない。
- `range` は `l ..< r` ではなく、2 つの値で受ける。文字列や組のキーにも使える。
- `range` 系の結果には、`enumerate.rev` のように個数を先に使う操作を使えない。
- `entries` は、表では `iter` と同じで、集合では `(要素, true)` を返す。

```nim
template iter*[K, V](t: SortedTable[K, V]): untyped
template range*[K, V](t: SortedTable[K, V]; l, r: K): untyped
template rangeFrom*[K, V](t: SortedTable[K, V]; l: K): untyped
template rangeUntil*[K, V](t: SortedTable[K, V]; r: K): untyped
template rangeThrough*[K, V](t: SortedTable[K, V]; r: K): untyped
# 集合にも同じ 5 つがある
```

`import competition` した後は、`range` と `set` を型クラスとして単独で書けない（`T is range` など）。`system.range` と書く。`range[0 .. 5]` と `set[char]` はそのまま使える。
