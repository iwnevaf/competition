import competition
import fold_contract
import std/[bitops, math, monotimes, random, times]

proc check[M, V](a: SegmentTree[M]; m: M; values: seq[V]) =
  a.checkTree(m, values)
  doAssert a.foldAll == a.fold

proc randomUpdatesMatchSeq() =
  randomUpdates(segmentTree, true, Additive[int](), rng, rng.rand(-10 .. 10), a, values, i, x):
    a.addAt(i, x)
    values[i] += x
  randomUpdates(segmentTree, true, Min[int](), rng, rng.rand(-10 .. 10), a, values, i, x):
    doAssert a.chminAt(i, x) == (x < values[i])
    values[i] = min(values[i], x)
  randomUpdates(segmentTree, true, Max[int](), rng, rng.rand(-10 .. 10), a, values, i, x):
    doAssert a.chmaxAt(i, x) == (x > values[i])
    values[i] = max(values[i], x)
  randomUpdates(segmentTree, true, Affine(), rng, (Mint.init(rng.rand(1 .. 10)), Mint.init(rng.rand(9))), a, values, i, x):
    a.set(i, a[i])
  randomUpdates(segmentTree, true, Matrix(), rng, [rng.rand(9), rng.rand(9), rng.rand(9), rng.rand(9)], a, values, i, x):
    a.opAt(i, a[i])
    values[i] = op(Matrix(), values[i], values[i])
  randomUpdates(segmentTree, true, Concat(), rng, $rng.rand('a' .. 'z'), a, values, i, x):
    if values[i].len < 8:
      a.opAt(i, a[i])
      values[i] = values[i] & values[i]

proc emptyAndOutOfRange() =
  var empty = newSeq[int]().segmentTree(Additive[int]())
  empty.check(Additive[int](), newSeq[int]())
  doAssert empty.foldAll == 0 and empty.fold == 0
  newSeq[int]().segmentTree(Min[int]()).check(Min[int](), newSeq[int]())
  doAssertRaises(Defect): empty.set(0, 1)
  doAssertRaises(Defect): empty.opAt(0, 1)
  doAssertRaises(Defect): empty.addAt(0, 1)
  doAssertRaises(Defect): empty.swap(0, 0)
  doAssertRaises(Defect): discard initSegmentTree(-1, Additive[int]())

  var low = [3, 1, 4].segmentTree(Min[int]())
  var high = [3, 1, 4].segmentTree(Max[int]())
  for i in [-1, 3, high(int), low(int)]:
    doAssertRaises(Defect): low.chminAt(i, -9)
    doAssertRaises(Defect): high.chmaxAt(i, 9)
  low.check(Min[int](), @[3, 1, 4])
  high.check(Max[int](), @[3, 1, 4])

  for n in [1, 3, 5]:
    let values = (1 .. n).iter.collect
    var a = values.segmentTree(Additive[int]())
    let size = nextPowerOfTwo(n)
    for i in [-size, -1, n, size - 1, size, high(int), low(int)]:
      if i in 0 ..< n: continue
      doAssertRaises(Defect): a.set(i, 9)
      doAssertRaises(Defect): a.opAt(i, 9)
      doAssertRaises(Defect): a.addAt(i, 9)
      doAssertRaises(Defect): a.swap(0, i)
      doAssertRaises(Defect): a.swap(i, 0)
      doAssertRaises(Defect): a.swap(i, i)
      a.check(Additive[int](), values)

proc constructorsAgree() =
  let m = Additive[int]()
  let values = @[3, 1, 4]
  let a = values.segmentTree(m)
  a.check(m, values)
  segmentTree([3, 1, 4], m).check(m, values)
  (0 ..< 3).iter.map(i => values[i]).segmentTree(m).check(m, values)
  (1 .. 3).segmentTree(m).check(m, @[1, 2, 3])
  var copy = a
  copy.set(0, 9)
  a.check(m, values)
  copy.check(m, @[9, 1, 4])
  for n in lengths:
    initSegmentTree(n, m).check(m, newSeq[int](n))
    initSegmentTree(n, Min[int]()).check(Min[int](), high(int).repeat.take(n).collect)
  var calls: seq[int]
  discard (0 ..< 3).iter.map(x => (calls.add x; x)).segmentTree(m)
  doAssert calls == @[0, 1, 2]
  doAssert not compiles(copy[0] = 2)
  doAssert not compiles(copy.addAt(0, "a"))
  var least = values.segmentTree(Min[int]())
  doAssert compiles(least.chminAt(0, 1))
  doAssert not compiles(least.addAt(0, 1))
  doAssert not compiles(least.chmaxAt(0, 1))
  doAssert not compiles(copy.chminAt(0, 1))

proc runningTotals[A](a: var A; updates: seq[(int, int)]): seq[int] =
  ## `seq` と `SegmentTree` のどちらでも同じに書ける更新。
  for (i, x) in updates:
    if x mod 2 == 0: a.addAt(i, x)
    else: a.set(i, x)
    a.swap(0, i)
    result.add a[i]
    result.add a.lookup(i + 1).get(-1)
  for (_, x) in a.entries: result.add x

proc replacesSeq() =
  var rng = initRand(7)
  for n in 1 .. 20:
    var values = (0 ..< n).iter.collect
    var tree = values.segmentTree(Additive[int]())
    let updates = (0 ..< 30).iter.map(_ => (rng.rand(n - 1), rng.rand(-9 .. 9))).collect
    doAssert values.runningTotals(updates) == tree.runningTotals(updates), $updates
    tree.check(Additive[int](), values)

proc tiesFollowTheMonoid() =
  let values = [Ordered(key: 1, tag: 0), Ordered(key: 1, tag: 1), Ordered(key: 2, tag: 2), Ordered(key: 2, tag: 3)]
  doAssert values.segmentTree(Min[Ordered]()).fold.tag == 0
  doAssert values.segmentTree(Max[Ordered]()).fold.tag == 3
  var a = values.segmentTree(Min[Ordered]())
  doAssert not a.chminAt(0, Ordered(key: 1, tag: 9))
  doAssert a[0].tag == 0

proc operationCountsWithoutCopies() =
  for n in 0 .. 33:
    let size = nextPowerOfTwo(max(n, 1))
    let h = countTrailingZeroBits(size)
    template within(limit: int) =
      doAssert opCalls <= limit, "n=" & $n & " used=" & $opCalls & " limit=" & $limit
      resetCalls()
    resetCalls()
    var a = (0 ..< n).iter.map(_ => Unique(value: 1)).segmentTree(Counting())
    within(size - 1)
    discard initSegmentTree(n, Counting())
    within(size - 1)
    for i in 0 ..< n:
      a.set(i, Unique(value: 2))
      within(h)
      a.opAt(i, Unique(value: 1))
      within(h + 1)
    for i in 0 ..< n:
      a.swap(i, n - 1 - i)
      within(2 * h)
    for l in 0 .. n:
      for r in l .. n:
        doAssert a.fold(l ..< r).value == 3 * (r - l)
        within(2 * h + 2)
    doAssert a.foldAll.value == 3 * n
    within(0)

proc typedUpdateCounts() =
  ## `Min`・`Max` の比較は、`chminAt`・`chmaxAt` 自身の 1 回と、更新時の演算の分だけ。
  for n in 1 .. 33:
    let h = countTrailingZeroBits(nextPowerOfTwo(n))
    var a = Tracked(v: 1).repeat.take(n).segmentTree(Additive[Tracked]())
    var low = Tracked(v: 0).repeat.take(n).segmentTree(Min[Tracked]())
    var high = Tracked(v: 0).repeat.take(n).segmentTree(Max[Tracked]())
    template within(limit: int) =
      doAssert trackedCalls <= limit, "n=" & $n & " used=" & $trackedCalls & " limit=" & $limit
      trackedCalls = 0
    trackedCalls = 0
    for i in 0 ..< n:
      a.addAt(i, Tracked(v: 2))
      within(h + 1)
      doAssert not low.chminAt(i, Tracked(v: 0))
      within(1)
      doAssert not high.chmaxAt(i, Tracked(v: 0))
      within(1)
      doAssert low.chminAt(i, Tracked(v: -1))
      within(h + 1)
      doAssert high.chmaxAt(i, Tracked(v: 1))
      within(h + 1)

proc largeInput() =
  ## 長さ・操作とも 50 万。上限は、並行する処理の負荷を見込んで release で 5 秒、ASan 付きのデバッグビルドで 60 秒（22 スレッドを他の処理が使う状態で 26 秒）。
  const n = 500_000
  let start = getMonoTime()
  var a = (0 ..< n).segmentTree(Min[int]())
  for i in 0 ..< n div 2:
    doAssert a.fold(i .. ^1) == i
    a.chminAt(i, -1)
    doAssert a.fold(i .. ^1) == -1
    doAssert a.fold(i + 1 .. ^1) == i + 1
  var c = initSegmentTree(n, Affine())
  for i in 0 ..< n: c.set(i, (Mint.init(2), Mint.init(1 - i)))
  var power = one(Mint)
  for l in countdown(n - 1, 0):
    power = power * 2
    let (p, q) = c.fold(l ..< n)
    doAssert p == power and p * (l + 1) + q == power + n, "l=" & $l
  let elapsed = getMonoTime() - start
  doAssert elapsed < initDuration(seconds = when defined(release): 5 else: 60), $elapsed

randomUpdatesMatchSeq()
emptyAndOutOfRange()
constructorsAgree()
replacesSeq()
tiesFollowTheMonoid()
operationCountsWithoutCopies()
typedUpdateCounts()
largeInput()
