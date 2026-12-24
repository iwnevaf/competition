import std/hashes
import std/options
import competition/lambda
import competition/lazy_iterator
import competition/sorted_table

type SortedCountTable*[K] = object
  ## 値ごとの出現回数を数える表。キーの昇順に並ぶ。Rust 版の `CountTable` に当たる。
  ##
  ## 回数が 0 のキーは持たない。含まれないキーの回数は 0 とみなす。
  ##
  ## - 作る: `values.countTable`、`initSortedCountTable[K]()`（宣言しただけの値も空の表になる）
  ## - 更新: `add`・`addMany`・`remove`・`set`・`erase`
  ## - 照会: `count`・`total`・`distinct`・`mode`・`iter`
  ##
  ## キーが `0 ..< m` の小さい整数なら、`seq` で数える `countTableDense` が速い。
  ##
  ## ```nim
  ## var t = [5, 1, 5, 3].countTable
  ## doAssert t.count(5) == 2
  ## doAssert t.mode == some((5, 2))
  ## t.remove(3)
  ## doAssert (t.total, t.distinct) == (3, 2)
  ## ```
  counts: SortedTable[K, int]
  sum: int

proc competitionCountsOf*[K](t: SortedCountTable[K]): lent SortedTable[K, int] {.inline.} =
  ## 回数表の中身。
  t.counts

proc initSortedCountTable*[K](): SortedCountTable[K] {.inline.} =
  ## 空の表を返す。どのキーの回数も 0。`O(1)`。
  discard

proc addMany*[K](t: var SortedCountTable[K]; key: sink K; times: int) {.inline.} =
  ## `key` の回数を `times` 増やす。0 なら何もしない。負なら `Defect`。`O(log d)`（`d` はキーの種類数）。
  doAssert times >= 0, "回数は 0 以上"
  if times > 0:
    t.sum += times
    t.counts.addAt(key, times)

proc add*[K](t: var SortedCountTable[K]; key: sink K) {.inline.} =
  ## `key` の回数を 1 増やす。`O(log d)`（`d` はキーの種類数）。
  t.addMany(key, 1)

proc remove*[K](t: var SortedCountTable[K]; key: K): bool {.inline, discardable.} =
  ## `key` の回数を 1 減らし、減らせたかを返す。回数が 0 なら何もせず `false`。`O(log d)`（`d` はキーの種類数）。
  ##
  ## 全件を消すには `erase` を使う。
  let p = competitionValueAt(t.counts, key)
  if p == nil: return false
  if p[] == 1: t.counts.erase(key)
  else: dec p[]
  dec t.sum
  true

proc count*[K](t: SortedCountTable[K]; key: K): int {.inline.} =
  ## `key` の回数を返す。含まれなければ 0。`O(log d)`（`d` はキーの種類数）。
  let p = competitionValueAt(t.counts, key)
  if p == nil: 0 else: p[]

proc total*[K](t: SortedCountTable[K]): int {.inline.} =
  ## 全キーの回数の合計を返す。`O(1)`。
  t.sum

proc `distinct`*[K](t: SortedCountTable[K]): int {.inline.} =
  ## 回数が 1 以上のキーの種類数を返す。`O(1)`。
  t.counts.len

proc len*[K](t: SortedCountTable[K]): int {.inline.} =
  ## 回数が 1 以上のキーの種類数を返す。`distinct` と同じ。`O(1)`。
  t.counts.len

proc isEmpty*[K](t: SortedCountTable[K]): bool {.inline.} =
  ## 回数が 1 以上のキーがないかを返す。`O(1)`。
  t.counts.len == 0

proc hasKey*[K](t: SortedCountTable[K]; key: K): bool {.inline.} =
  ## `key` の回数が 1 以上かを返す。`O(log d)`。
  t.counts.hasKey(key)

proc lookup*[K](t: SortedCountTable[K]; key: K): Option[int] {.inline.} =
  ## `key` の回数を `some` で返す。含まれなければ `none`。`O(log d)`（`d` はキーの種類数）。
  t.counts.lookup(key)

template iter*[K](t: SortedCountTable[K]): untyped =
  ## `(キー, 回数)` をキーの昇順に返す。回数は 1 以上。`rev` も使える。全体で `O(d)`（`d` はキーの種類数）。走査し終えるまで、表を変更しない。
  block:
    template view(x: untyped): untyped = competitionWhole(competitionCountsOf(x), (K, int))
    iterFrom(t, view)

template entries*[K](t: SortedCountTable[K]): untyped =
  ## `(キー, 回数)` をキーの昇順に返す。`iter` と同じ。全体で `O(d)`（`d` はキーの種類数）。走査し終えるまで、表を変更しない。
  iter(t)

proc mode*[K](t: SortedCountTable[K]): Option[(K, int)] {.inline.} =
  ## 回数が最大のキーと、その回数を `some` で返す。同数なら最小のキーを選ぶ。空なら `none`。`O(d)`（`d` はキーの種類数）。
  t.counts.iter.minByKey((_, n) => -n)

proc set*[K](t: var SortedCountTable[K]; key: sink K; times: int) {.inline.} =
  ## `key` の回数を `times` に置き換える。0 ならキーを消す。負なら `Defect`。`O(log d)`（`d` はキーの種類数）。
  doAssert times >= 0, "回数は 0 以上"
  let p = competitionValueAt(t.counts, key)
  if p == nil:
    if times > 0:
      t.sum += times
      t.counts.set(key, times)
  else:
    t.sum = t.sum - p[] + times
    if times > 0: p[] = times
    else: t.counts.erase(key)

proc addAt*[K](t: var SortedCountTable[K]; key: sink K; delta: int) {.inline.} =
  ## `key` の回数を `delta` 増やす。`addMany` と同じ。`O(log d)`（`d` はキーの種類数）。
  t.addMany(key, delta)

proc insertIfAbsent*[K](t: var SortedCountTable[K]; key: sink K; times: int): bool {.inline, discardable.} =
  ## `times` が 1 以上で `key` がなければ登録して `true`。そうでなければ何もせず `false`。負なら `Defect`。`O(log d)`。
  doAssert times >= 0, "回数は 0 以上"
  if times == 0 or t.counts.hasKey(key): return false
  t.addMany(key, times)
  true

proc erase*[K](t: var SortedCountTable[K]; key: K): Option[int] {.inline, discardable.} =
  ## `key` の全件を消し、消す前の回数を返す。含まれなければ `none`。`O(log d)`。
  result = t.counts.erase(key)
  if result.isSome: t.sum -= result.get

proc clear*[K](t: var SortedCountTable[K]) =
  ## すべてのキーを消して空にする。`O(d)`（`d` はキーの種類数）。
  t.counts.clear
  t.sum = 0

proc `==`*[K](a, b: SortedCountTable[K]): bool =
  ## 同じ多重集合かを返す。`O(d)`。
  mixin `==`
  a.sum == b.sum and a.counts == b.counts

proc hash*[K](t: SortedCountTable[K]): Hash =
  ## `==` と矛盾しないハッシュ値を返す。`O(d)`。
  mixin hash
  hash(t.counts)

proc `$`*[K](t: SortedCountTable[K]): string =
  ## `{キー: 回数}` の形の文字列を返す。
  mixin `$`
  $t.counts

proc competitionCountTable[X](it: X): SortedCountTable[IterItem(X)] {.inline.} =
  ## `countTable` の本体。
  competitionDrain(it, x): result.add competitionGive(X, x)

proc countTable*[C](values: C): auto {.inline.} =
  ## `values` の各値の出現回数を数えた表を返す。`["a", "b", "a"].countTable.count("a")` は 2。`O(n log d)`（`d` は値の種類数）。
  mixin iter
  competitionCountTable(values.iter)

proc competitionOutside(v, size: int): string =
  "値 " & $v & " が 0 ..< size の外（size = " & $size & "）"

proc competitionCountTableDense[X](it: X; size: int): seq[int] {.inline.} =
  ## `countTableDense` の本体。
  mixin iterEach
  doAssert size >= 0, "countTableDense の大きさは 0 以上"
  result = newSeq[int](size)
  for x in it.iterEach:
    let v = int(x)
    if v < 0 or v >= size: raise newException(AssertionDefect, competitionOutside(v, size))
    inc result[v]

proc countTableDense*[C](values: C; size: int): seq[int] {.inline.} =
  ## `0 ..< size` の値の出現回数を、長さ `size` の `seq` で返す。`w[x]` が `x` の回数になる。`O(n + size)`。
  ##
  ## `0 ..< size` の外の値があるか、`size` が負なら `Defect`。
  ##
  ## ```nim
  ## doAssert [0, 2, 2, 1].countTableDense(3) == @[1, 1, 2]
  ## ```
  mixin iter
  competitionCountTableDense(values.iter, size)
