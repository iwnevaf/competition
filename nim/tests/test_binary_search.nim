import competition
import std/random

template raises(body: untyped): bool =
  block:
    var raised = false
    try: discard body
    except AssertionDefect: raised = true
    raised

proc boundaries[T](first, last, cut, expected: T; previous: Option[T]) =
  ## `cut` 以上で真になる判定。`expected` と `previous` は `firstTrue` と、反転した判定の `lastTrue` の答え。
  template check(value: T): bool =
    doAssert first <= value and value <= last, $(first, last, value)
    value >= cut
  doAssert firstTrue(first .. last, x => check(x)) == expected, $(first, last, cut)
  doAssert (first .. last).firstTrue(x => check(x)) == expected, $(first, last, cut)
  doAssert lastTrue(first .. last, x => not check(x)) == previous, $(first, last, cut)
  doAssert (first .. last).lastTrue(x => not check(x)) == previous, $(first, last, cut)

proc fixed() =
  boundaries(3, 2, 3, 3, none(int))
  boundaries(-5, -5, -5, -5, none(int))
  boundaries(-5, -5, -4, -4, some(-5))
  boundaries(-6, -4, -5, -5, some(-6))
  boundaries(-2, 2, 0, 0, some(-1))
  let a = [2, 5, 7, 11]
  doAssert firstTrue(0 ..< a.len, i => a[i] >= 5) == 1 and firstTrue(0 ..< a.len, i => a[i] >= 12) == 4
  doAssert (-8 ..< 3).lastTrue(x => x < -2) == some(-3)

proc emptyAndReversed() =
  var calls = 0
  template count(value: bool): bool =
    inc calls
    value
  for n in [0, 5, -3, low(int) + 1, high(int)]:
    doAssert firstTrue(n ..< n, _ => count(true)) == n and lastTrue(n ..< n, _ => count(true)) == none(int)
  doAssert firstTrue(1'u8 .. 0'u8, _ => count(true)) == 1'u8 and lastTrue(1'u64 .. 0'u64, _ => count(true)).isNone
  for (a, b) in [(5, 2), (5, 3), (0, -2), (high(int), low(int)), (high(int), high(int) - 2)]:
    doAssert raises(firstTrue(a .. b, _ => count(false))) and raises(lastTrue(a .. b, _ => count(false)))
  doAssert raises(firstTrue(200'u8 .. 100'u8, _ => count(false)))
  doAssert raises(lastTrue(high(uint64) .. 0'u64, _ => count(false)))
  doAssert calls == 0

proc limits[T]() =
  let (lo, hi) = (low(T), high(T))
  boundaries(lo, hi - 1, lo, lo, none(T))
  boundaries(lo, hi - 1, lo + 1, lo + 1, some(lo))
  boundaries(lo, hi - 1, hi - 1, hi - 1, some(hi - 2))
  boundaries(lo, hi - 1, hi, hi, some(hi - 1))
  boundaries(lo, lo + 1, lo + 1, lo + 1, some(lo))
  boundaries(hi - 2, hi - 1, hi - 1, hi - 1, some(hi - 2))
  boundaries(lo, hi, hi, hi, some(hi - 1))
  boundaries(lo, hi, lo, lo, none(T))
  boundaries(hi, hi, hi, hi, none(T))
  doAssert lastTrue(lo .. hi, _ => true) == some(hi) and lastTrue(hi .. hi, _ => true) == some(hi)
  doAssert raises(firstTrue(lo .. hi, _ => false)) and raises(firstTrue(hi .. hi, _ => false))
  doAssert firstTrue(lo .. lo, _ => false) == lo + 1 and lastTrue(lo .. lo, _ => false) == none(T)

proc allLimits() =
  limits[int8]()
  limits[int16]()
  limits[int32]()
  limits[int64]()
  limits[int]()
  limits[uint8]()
  limits[uint16]()
  limits[uint32]()
  limits[uint64]()
  limits[uint]()

proc linear[T](first, last, cut: T) =
  var expected = last + 1
  var previous = none(T)
  for x in countdown(last, first):
    if x >= cut: expected = x
  for x in first .. last:
    if x < cut: previous = some(x)
  boundaries(first, last, cut, expected, previous)

proc small() =
  for a in -5 .. 5:
    for b in a - 1 .. 5:
      for cut in -6 .. 7: linear(a, b, cut)
  for a in low(int8) .. low(int8) + 4:
    for b in a .. low(int8) + 4:
      for cut in low(int8) .. low(int8) + 5: linear(a, b, cut)

proc randomRanges() =
  var rng = initRand(1)
  for _ in 0 ..< 2_000:
    let (a, b, cut) = (rng.rand(-100 .. 100), rng.rand(-100 .. 100), rng.rand(-101 .. 101))
    linear(min(a, b), max(a, b) - 1, cut)

proc halfOpen(first, stop, cut: int): seq[int] =
  ## Rust 版の半開区間の探索が調べる値。
  var (lo, hi) = (first, stop)
  while lo < hi:
    let mid = (lo + hi) shr 1
    result.add mid
    if mid >= cut: hi = mid else: lo = mid + 1

proc sameCandidates() =
  ## 調べる値と順序が Rust 版と一致する（したがって回数の上限も同じ）。
  for a in 0 .. 20:
    for b in a .. 20:
      for cut in a .. b:
        var seen: seq[int]
        discard firstTrue(a ..< b, x => (seen.add x; x >= cut))
        doAssert seen == halfOpen(a, b, cut), $(a, b, cut)
        seen.setLen 0
        discard lastTrue(a ..< b, x => (seen.add x; x < cut))
        doAssert seen == halfOpen(a, b, cut), $(a, b, cut)

proc callCounts() =
  for cut in [low(int), -1, 0, 1, high(int)]:
    var calls = 0
    doAssert firstTrue(low(int) ..< high(int), x => (inc calls; x >= cut)) == cut
    doAssert calls <= 64, $(cut, calls)
    calls = 0
    discard lastTrue(low(int) .. high(int), x => (inc calls; x < cut))
    doAssert calls <= 65, $(cut, calls)
  var calls = 0
  doAssert firstTrue(0 ..< 1000, x => (inc calls; x >= 1000)) == 1000 and calls <= 10

proc rangeTypes() =
  let (n, k, m) = (Natural(5), 7'i64, 9'i32)
  doAssert firstTrue(0 ..< n, x => x - 9 >= 0) == 5 and firstTrue(0 ..< k, x => x >= 9) == 7
  doAssert firstTrue(0'i32 ..< m, x => x >= 9) is int32 and lastTrue(Natural(1) .. n, x => x - 3 < 0) == some(2)
  doAssert not compiles(firstTrue(0'i32 .. 5'i64, x => true))
  proc atLeastThree(x: int): bool = x >= 3
  let limit = 4
  let closure = proc(x: int): bool = x >= limit
  doAssert firstTrue(0 .. 9, atLeastThree) == 3 and firstTrue(0 .. 9, closure) == 4

proc nested() =
  ## 判定の中の探索と、範囲を 1 回だけ評価すること。
  let a = @[@[1, 4], @[2, 9], @[7, 8]]
  doAssert firstTrue(0 ..< 10, x => a.iter.map(r => firstTrue(0 ..< r.len, i => r[i] >= x)).sum >= 3) == 5
  var calls = 0
  proc size(): int =
    inc calls
    10
  doAssert firstTrue(0 ..< size(), x => x >= 4) == 4 and calls == 1
  let sc = initScanner("3 4")
  doAssert firstTrue(0 ..< a[0].iter.map(x => x * 2).sum, x => x >= 7) == 7
  doAssert lastTrue(0 .. sc.readSeq(2, s => s.nextInt).iter.sum, x => x < 9) == some(7)
  doAssert @[firstTrue(0 ..< 9, x => x >= 4)].iter.map(x => x + 1).sum == 5
  doAssert (0 ..< firstTrue(0 ..< 9, x => x >= 4)).iter.map(x => x + 1).sum == 10
  doAssert lastTrue(0 ..< 9, x => x < 4).iter.map(x => x + 1).sum == 4

fixed()
emptyAndReversed()
allLimits()
small()
randomRanges()
sameCandidates()
callCounts()
rangeTypes()
nested()
