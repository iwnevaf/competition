import std/options
import std/typetraits
import competition/lazy_iterator
import competition/sorted_table

type CoordinateCompression*[T] = object
  ## 値の列に現れる異なる値を、昇順に並べた表。値と順位 `0 ..< len` を互いに変換する。
  ##
  ## `compress`（順位の列も返す）か `initCoordinateCompression`（表だけ）で作る。
  ## 順位から値は `value`・`values`、値から順位は `rank`・`lowerBound`・`upperBound` で求める。
  ## `lo` 以上 `hi` 以下の値の順位は `lowerBound(lo) ..< upperBound(hi)`。
  ##
  ## ```nim
  ## let (ranks, table) = [30, 10, 20, 10].compress
  ## doAssert ranks == @[2, 0, 1, 0]
  ## doAssert table.values == @[10, 20, 30]
  ## ```
  table: seq[T]

template competitionStableSort(a: untyped; x, y, less: untyped) =
  block:
    type
      T = typeof(a[0])
      Raw = array[sizeof(T), byte]
      Items = ptr UncheckedArray[T]
      Raws = ptr UncheckedArray[Raw]
    const run = 8
    let n = a.len
    if n > 1:
      const mask = uint(alignof(T) - 1)
      var buffer = newSeqUninit[byte](n * sizeof(T) + alignof(T))
      var src = cast[Items](addr a[0])
      var dst = cast[Items]((cast[uint](addr buffer[0]) + mask) and not mask)
      for l in countup(0, n - 1, run):
        for i in l + 1 ..< min(l + run, n):
          var held {.cursor, noinit.}: T
          copyMem(addr held, addr src[i], sizeof(T))
          var j = i
          while j > l and (
              block:
                template x: untyped = held
                template y: untyped = src[j - 1]
                less):
            cast[Raws](src)[j] = cast[Raws](src)[j - 1]
            dec j
          copyMem(addr src[j], addr held, sizeof(T))
      var width = run
      while width < n:
        for l in countup(0, n - 1, 2 * width):
          let (m, r) = (min(l + width, n), min(l + 2 * width, n))
          var (i, j, k) = (l, m, l)
          while i < m and j < r:
            let right = (
              block:
                template x: untyped = src[j]
                template y: untyped = src[i]
                ord(less))
            cast[Raws](dst)[k] = cast[Raws](src)[i + (j - i) * right]
            j += right
            i += 1 - right
            inc k
          if i < m: copyMem(addr dst[k], addr src[i], (m - i) * sizeof(T))
          if j < r: copyMem(addr dst[k + m - i], addr src[j], (r - j) * sizeof(T))
        swap(src, dst)
        width *= 2
      if src != cast[Items](addr a[0]): copyMem(addr a[0], src, n * sizeof(T))

proc competitionCompression[X](it: X): CoordinateCompression[IterItem(X)] =
  ## `initCoordinateCompression` の本体。
  mixin `<`
  var a = it.collect
  competitionStableSort(a, x, y, x < y)
  var n = 0
  for i in 0 ..< a.len:
    if n == 0 or a[n - 1] < a[i]:
      if n < i: a[n] = move(a[i])
      inc n
  a.setLen(n)
  result.table = move(a)

proc competitionCompress[X](it: X): (seq[int], CoordinateCompression[IterItem(X)]) =
  ## `compress` の本体。
  mixin `<`
  type T = IterItem(X)
  var a = it.collect
  result[0] = newSeq[int](a.len)
  template table: untyped = result[1].table
  when supportsCopyMem(T) and sizeof(T) <= 16:
    var order = newSeqOfCap[(T, int)](a.len)
    for i, v in a: order.add (v, i)
    competitionStableSort(order, x, y, x[0] < y[0])
  else:
    let p = cast[ptr UncheckedArray[T]](if a.len > 0: addr a[0] else: nil)
    var order = newSeqOfCap[(tuple[], int)](a.len)
    for i in 0 ..< a.len: order.add ((), i)
    competitionStableSort(order, x, y, p[x[1]] < p[y[1]])
  for (_, i) in order:
    if table.len == 0 or table[^1] < a[i]: table.add move(a[i])
    result[0][i] = table.len - 1

proc initCoordinateCompression*[C](values: C): auto {.inline.} =
  ## `values` に現れる異なる値を昇順に並べた表を返す。空の列なら空の表。`O(n log n)`。
  ##
  ## 大小が等しい値は 1 つにまとめ、最初に現れたものを残す。各要素の順位も欲しいなら `compress` を使う。
  mixin iter
  competitionCompression(values.iter)

proc compress*[C](values: C): auto {.inline.} =
  ## `values` の各要素の順位の列と、順位の表の組を返す。`O(n log n)`。
  ##
  ## 順位は、`values` に現れる異なる値を昇順に並べたときの位置（0 始まり）。返す `(ranks, table)` は
  ## `table.value(ranks[i]) == values[i]` を満たす。同じ値を区別したいときは `(値, 番号)` の組にして渡す。
  ##
  ## ```nim
  ## let (ranks, table) = [30, 10, 20, 10].compress
  ## doAssert ranks == @[2, 0, 1, 0]
  ## doAssert table.len == 3
  ## ```
  mixin iter
  competitionCompress(values.iter)

proc len*[T](cc: CoordinateCompression[T]): int {.inline.} =
  ## 異なる値の個数を返す。順位は 0 以上 `len` 未満。`O(1)`。
  cc.table.len

proc isEmpty*[T](cc: CoordinateCompression[T]): bool {.inline.} =
  ## 表が空かを返す。`O(1)`。
  cc.table.len == 0

proc value*[T](cc: CoordinateCompression[T]; rank: int): lent T {.inline.} =
  ## 順位が `rank` の値、つまり `rank + 1` 番目に小さい値を返す。`0 ..< len` の外なら `Defect`。`O(1)`。
  cc.table[rank]

proc values*[T](cc: CoordinateCompression[T]): lent seq[T] {.inline.} =
  ## 異なる値を昇順に並べた列を返す。`O(1)`。
  cc.table

template competitionValues(cc: untyped): untyped =
  cast[ptr UncheckedArray[typeof(cc.table[0])]](if cc.table.len > 0: unsafeAddr cc.table[0] else: nil)

proc lowerBound*[T](cc: CoordinateCompression[T]; value: T): int {.inline.} =
  ## `value` 以上の最小の値の順位を返す。なければ `len`。表にない値も渡せる。`O(log len)`。
  competitionLowerIn(competitionValues(cc), cc.table.len, value)

proc upperBound*[T](cc: CoordinateCompression[T]; value: T): int {.inline.} =
  ## `value` より大きい最小の値の順位を返す。なければ `len`。表にない値も渡せる。`O(log len)`。
  competitionUpperIn(competitionValues(cc), cc.table.len, value)

proc rank*[T](cc: CoordinateCompression[T]; value: T): Option[int] =
  ## `value` の順位、つまり表の中で `value` より小さい値の個数を返す。表になければ `none`。`O(log len)`。
  mixin `<`
  let i = cc.lowerBound(value)
  if i < cc.table.len and not (value < cc.table[i]): result = some(i)
