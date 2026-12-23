import competition
import fold_contract
import std/[bitops, math, monotimes, random, times]

type Gcd = object
  ## 逆元のない可換モノイド。

proc identity(m: Gcd): int = 0
proc op(m: Gcd; a, b: int): int = gcd(a, b)
template isCommutative(M: typedesc[Gcd]): bool = true

type VectorSum = object
  ## 32 バイトの値の加算。値は参照で渡される。

proc identity(m: VectorSum): array[4, int] = discard
proc op(m: VectorSum; a, b: array[4, int]): array[4, int] =
  for i in 0 .. 3: result[i] = a[i] + b[i]
proc inv(m: VectorSum; a: array[4, int]): array[4, int] =
  for i in 0 .. 3: result[i] = -a[i]
template isCommutative(M: typedesc[VectorSum]): bool = true

proc randomGroupUpdatesMatchSeq() =
  randomUpdates(fenwickTree, true, Additive[int](), rng, rng.rand(-10 .. 10), a, values, i, x):
    a.addAt(i, x)
    values[i] += x
  randomUpdates(fenwickTree, true, Additive[Mint](), rng, Mint.init(rng.rand(998244352)), a, values, i, x):
    a.addAt(i, x)
    values[i] += x
  randomUpdates(fenwickTree, true, VectorSum(), rng, [rng.rand(9), rng.rand(9), rng.rand(9), 1], a, values, i, x):
    if values[i][3] < 1000:
      a.opAt(i, a[i])
      values[i] = op(VectorSum(), values[i], values[i])

proc randomMonoidUpdatesMatchSeq() =
  randomUpdates(fenwickTree, false, Additive[uint](), rng, uint(rng.rand(20)), a, values, i, x):
    a.addAt(i, x)
    values[i] += x
  randomUpdates(fenwickTree, false, Min[int](), rng, rng.rand(-10 .. 10), a, values, i, x):
    doAssert a.chminAt(i, x) == (x < values[i])
    values[i] = min(values[i], x)
  randomUpdates(fenwickTree, false, Max[int](), rng, rng.rand(-10 .. 10), a, values, i, x):
    doAssert a.chmaxAt(i, x) == (x > values[i])
    values[i] = max(values[i], x)
  randomUpdates(fenwickTree, false, Gcd(), rng, rng.rand(99) * 6, a, values, i, x):
    a.opAt(i, a[i])

proc emptyAndOutOfRange() =
  let m = Additive[int]()
  for n in [0, 1, 3, 4]:
    let values = (1 .. n).iter.collect
    var a = values.fenwickTree(m)
    a.checkTree(m, values)
    for i in [-1, n, high(int), low(int)]:
      doAssertRaises(Defect): a.set(i, 9)
      doAssertRaises(Defect): a.opAt(i, 9)
      doAssertRaises(Defect): a.addAt(i, 9)
      doAssertRaises(Defect): a.swap(0, i)
      doAssertRaises(Defect): a.swap(i, 0)
      doAssertRaises(Defect): a.swap(i, i)
      a.checkTree(m, values)
  doAssertRaises(Defect): discard initFenwickTree(-1, m)
  newSeq[int]().fenwickTree(Max[int]()).checkTree(Max[int](), newSeq[int]())
  var low = [3, 1, 4].fenwickTree(Min[int]())
  var high = [3, 1, 4].fenwickTree(Max[int]())
  for i in [-1, 3, high(int), low(int)]:
    doAssertRaises(Defect): low.chminAt(i, -9)
    doAssertRaises(Defect): high.chmaxAt(i, 9)
  low.checkTree(Min[int](), @[3, 1, 4])
  high.checkTree(Max[int](), @[3, 1, 4])

proc constructorsAgree() =
  let m = Additive[int]()
  let values = @[3, 1, 4]
  let a = values.fenwickTree(m)
  a.checkTree(m, values)
  fenwickTree([3, 1, 4], m).checkTree(m, values)
  (0 ..< 3).iter.map(i => values[i]).fenwickTree(m).checkTree(m, values)
  var copy = a
  copy.set(0, 9)
  a.checkTree(m, values)
  copy.checkTree(m, @[9, 1, 4])
  for n in lengths: initFenwickTree(n, m).checkTree(m, newSeq[int](n))
  var calls: seq[int]
  discard (0 ..< 3).iter.map(x => (calls.add x; x)).fenwickTree(m)
  doAssert calls == @[0, 1, 2]

proc unsupportedOperations() =
  var sum = [1].fenwickTree(Additive[int]())
  doAssert compiles(sum.set(0, 2)) and compiles(sum.swap(0, 0)) and compiles(sum.fold(0 .. 0)) and compiles(sum.fold)
  doAssert not compiles(sum[0] = 2)
  doAssert not compiles(sum.chmaxAt(0, 2))
  var best = [1].fenwickTree(Max[int]())
  doAssert compiles(best.opAt(0, 2)) and compiles(best.chmaxAt(0, 2))
  doAssert not compiles(best.set(0, 2))
  doAssert not compiles(best.swap(0, 0))
  doAssert not compiles(best.fold(0 .. 0))
  doAssert not compiles(best.fold)
  doAssert not compiles(best.addAt(0, 2))
  doAssert not compiles(best.chminAt(0, 2))
  var count = [1'u].fenwickTree(Additive[uint]())
  doAssert compiles(count.addAt(0, 2'u)) and not compiles(count.fold(0 .. 0))
  doAssert not compiles([1].fenwickTree(Multiplicative[int]()))
  doAssert not compiles(initFenwickTree(1, Multiplicative[int]()))
  doAssert not compiles([[1, 0, 0, 1]].fenwickTree(Matrix()))

proc useSharedOperations[C](a: var C): (int, seq[int]) =
  a.set(0, 10)
  a.addAt(1, 5)
  a.opAt(1, 1)
  a.swap(0, 2)
  (a.fold(1 .. ^1), a.values)

proc swapsInForSegmentTree() =
  var segment = [1, 2, 3].segmentTree(Additive[int]())
  var fenwick = [1, 2, 3].fenwickTree(Additive[int]())
  let expected = (18, @[3, 8, 10])
  doAssert segment.useSharedOperations == expected
  doAssert fenwick.useSharedOperations == expected

proc operationCountsWithoutCopies() =
  for n in 0 .. 33:
    let h = if n == 0: 0 else: fastLog2(n) + 1
    template within(ops, invs: int) =
      doAssert opCalls <= ops and invCalls <= invs, "n=" & $n & " op=" & $opCalls & " inv=" & $invCalls
      resetCalls()
    resetCalls()
    var a = (0 ..< n).iter.map(_ => Unique(value: 1)).fenwickTree(Counting())
    within(2 * n, 0)
    discard initFenwickTree(n, Counting())
    within(2 * n, 0)
    for i in 0 ..< n:
      a.set(i, Unique(value: 2))
      within(h + 1, 1)
      a.opAt(i, Unique(value: 1))
      within(h + 1, 0)
      doAssert a[i].value == 3
    for i in 0 ..< n:
      for j in 0 ..< n:
        a.swap(i, j)
        within(2 * h + 2, 2)
    for l in 0 .. n:
      doAssert a.prefixFold(l).value == 3 * l
      within(h, 0)
      for r in l .. n:
        doAssert a.fold(l ..< r).value == 3 * (r - l)
        within(2 * h + 1, 1)

proc typedUpdateCounts() =
  ## 比較は、`chminAt`・`chmaxAt` 自身の 1 回と、更新時の演算の分だけ。
  for n in 1 .. 33:
    let h = fastLog2(n) + 1
    var low = Tracked(v: 0).repeat.take(n).fenwickTree(Min[Tracked]())
    var high = Tracked(v: 0).repeat.take(n).fenwickTree(Max[Tracked]())
    template within(limit: int) =
      doAssert trackedCalls <= limit, "n=" & $n & " used=" & $trackedCalls & " limit=" & $limit
      trackedCalls = 0
    trackedCalls = 0
    for i in 0 ..< n:
      doAssert not low.chminAt(i, Tracked(v: 0))
      within(1)
      doAssert not high.chmaxAt(i, Tracked(v: 0))
      within(1)
      doAssert low.chminAt(i, Tracked(v: -1))
      within(h + 1)
      doAssert high.chmaxAt(i, Tracked(v: 1))
      within(h + 1)

proc nearIntegerLimits() =
  ## 節点と接頭辞の値は表現できるが、連続しない区間の和はあふれる入力。
  let m = Additive[int]()
  let values = @[high(int), 0, 0, 0, -1, 0, 0, 1]
  let a = values.fenwickTree(m)
  doAssert a.prefixFold(8) == high(int)
  a.checkReads(values)
  var b = [1, 1 shl 62].fenwickTree(m)
  b.swap(0, 1)
  doAssert b.values == @[1 shl 62, 1]
  b.swap(1, 0)
  doAssert (b.prefixFold(1), b.prefixFold(2)) == (1, (1 shl 62) + 1)
  let c = [high(int), -1, 1].fenwickTree(m)
  doAssert c.prefixFold(3) == high(int)
  doAssert c.fold(1 ..< 3) == 0

proc largeInput() =
  ## 長さ・操作とも 50 万。上限は、並行する処理の負荷を見込んで release で 5 秒、ASan 付きのデバッグビルドで 20 秒。
  const n = 500_000
  let start = getMonoTime()
  var a = 1.repeat.take(n).fenwickTree(Additive[int]())
  for i in 0 ..< n div 2:
    a.set(i, 2)
    doAssert a.fold(0 .. ^1) == n + i + 1
  var seen = initFenwickTree(n, Additive[int]())
  var inversions = 0
  for i in 0 ..< n:
    let x = n - 1 - i
    inversions += i - seen.prefixFold(x + 1)
    seen.addAt(x, 1)
  doAssert inversions == n * (n - 1) div 2
  let elapsed = getMonoTime() - start
  doAssert elapsed < initDuration(seconds = when defined(release): 5 else: 20), $elapsed

randomGroupUpdatesMatchSeq()
randomMonoidUpdatesMatchSeq()
emptyAndOutOfRange()
constructorsAgree()
unsupportedOperations()
swapsInForSegmentTree()
operationCountsWithoutCopies()
typedUpdateCounts()
nearIntegerLimits()
largeInput()
