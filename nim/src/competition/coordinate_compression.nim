import std/options
import std/typetraits
import competition/lazy_iterator
import competition/sorted_table

type CoordinateCompression*[T] = object
  ## 昇順・重複なしに並べた値の表。値と順位 `0 ..< len` を対応づける。
  ##
  ## `a < b` でも `b < a` でもない値は 1 つにまとめる。値の閉区間 `[lo, hi]` に入る順位は `lowerBound(lo) ..< upperBound(hi)`。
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
  ## `values` から表を作る。同じ値が複数あれば、最初のものを残す。`O(n log n)`。
  mixin iter
  competitionCompression(values.iter)

proc compress*[C](values: C): auto {.inline.} =
  ## 各要素の順位の `seq` と、順位の表の組を返す。`O(n log n)`。
  ##
  ## 順位は入力と同じ順に並ぶ。表は `initCoordinateCompression` で作るものと同じ。
  mixin iter
  competitionCompress(values.iter)

proc len*[T](cc: CoordinateCompression[T]): int {.inline.} =
  ## 異なる値の個数。
  cc.table.len

proc isEmpty*[T](cc: CoordinateCompression[T]): bool {.inline.} =
  ## 表が空か。
  cc.table.len == 0

proc value*[T](cc: CoordinateCompression[T]; rank: int): lent T {.inline.} =
  ## 順位 `rank` の値。範囲外なら `Defect`。`O(1)`。
  cc.table[rank]

proc values*[T](cc: CoordinateCompression[T]): lent seq[T] {.inline.} =
  ## 昇順・重複なしの値の列。
  cc.table

template competitionValues(cc: untyped): untyped =
  cast[ptr UncheckedArray[typeof(cc.table[0])]](if cc.table.len > 0: unsafeAddr cc.table[0] else: nil)

proc lowerBound*[T](cc: CoordinateCompression[T]; value: T): int {.inline.} =
  ## `value` 以上の最小の順位。なければ `len`。表にない値も使える。`O(log n)`。
  competitionLowerIn(competitionValues(cc), cc.table.len, value)

proc upperBound*[T](cc: CoordinateCompression[T]; value: T): int {.inline.} =
  ## `value` より大きい最小の順位。なければ `len`。表にない値も使える。`O(log n)`。
  competitionUpperIn(competitionValues(cc), cc.table.len, value)

proc rank*[T](cc: CoordinateCompression[T]; value: T): Option[int] =
  ## `value` の順位。表になければ `none`。`O(log n)`。
  mixin `<`
  let i = cc.lowerBound(value)
  if i < cc.table.len and not (value < cc.table[i]): result = some(i)
