import competition
import std/[algorithm, monotimes, random, sequtils, times]

const
  slow = defined(useMalloc)
  limit = initDuration(seconds = 5)

proc fixedCases() =
  let none0: seq[int] = @[]
  let e = none0.countTable
  doAssert e.isEmpty and e.total == 0 and e.distinct == 0 and e.len == 0 and e.count(1) == 0
  doAssert e.mode.isNone and e.iter.count == 0 and e == initSortedCountTable[int]() and $e == "{:}"
  doAssert [7'u8].countTable.iter.collect == @[(7'u8, 1)]
  let same = newSeqWith(5, 4).countTable
  doAssert same.iter.collect == @[(4, 5)] and same.total == 5 and same.distinct == 1
  let d = [3, -1, 2].countTable
  doAssert d.iter.collect == @[(-1, 1), (2, 1), (3, 1)] and d.total == 3 and d.distinct == 3
  let t = [1, 1, 2].countTable
  doAssert t.count(1) == 2 and t.count(2) == 1 and t.count(0) == 0 and t.count(high(int)) == 0

proc updates() =
  var t: SortedCountTable[int]
  t.addMany(5, 0)
  doAssert t.isEmpty and t == initSortedCountTable[int]()
  t.addMany(5, 3)
  t.addMany(5, 0)
  t.add(5)
  doAssert t.iter.collect == @[(5, 4)] and t.total == 4
  t = [1, 1, 2].countTable
  doAssert not t.remove(3) and t.remove(1) and t.count(1) == 1 and t.remove(1) and not t.remove(1)
  doAssert t.count(1) == 0 and t.total == 1
  t = [1, 2, 2].countTable
  doAssert t.remove(1) and t.distinct == 1 and t.iter.collect == @[(2, 2)] and t == [2, 2].countTable
  doAssert t.remove(2) and t.remove(2) and t.isEmpty and t.mode.isNone and t == initSortedCountTable[int]()
  var b: SortedCountTable[int]
  b.addMany(3, 2)
  b.add(1)
  b.add(9)
  b.remove(9)
  doAssert b == [1, 3, 3].countTable and b == [3, 1, 3].countTable and b != [1, 3].countTable
  let copy = b
  b.add(1)
  doAssert copy.count(1) == 1 and copy.total == 3 and b != copy
  for body in 0 .. 3:
    doAssertRaises(Defect):
      case body
      of 0: b.addMany(1, -1)
      of 1: b.set(1, -1)
      of 2: b.insertIfAbsent(100, -1)
      else: b.addAt(1, -1)
  doAssert b.count(1) == 2 and b.total == 4

proc modes() =
  doAssert [5, 2, 5, 2, 9].countTable.mode == some((2, 2))
  doAssert [9, 9, 1, 1, 4, 4, 0].countTable.mode == some((1, 2))
  doAssert [-3, 8, 8].countTable.mode == some((8, 2)) and [-3, 8].countTable.mode == some((-3, 1))

proc strings() =
  var t = ["b", "a", "b"].countTable
  doAssert t.count("a") == 1 and t.count("b") == 2 and t.count("c") == 0
  doAssert t.remove("b") and t.count("b") == 1 and t.mode == some(("a", 1)) and $t == """{"a": 1, "b": 1}"""

proc sources() =
  ## 値の列は、変数・一時的な値・イテレータ・ラムダを含む式のどれでも渡せる。
  let a = @[4, 1, 4, 4, 2, 1]
  let expected = a.countTable
  doAssert a.iter.countTable == expected and @[1, 1, 2, 4, 4, 4].countTable == expected
  doAssert a.iter.map(x => x * 2).countTable == [8, 2, 8, 8, 4, 2].countTable
  doAssert a.iter.map(x => x + 0).countTableDense(5) == @[0, 2, 1, 0, 3]
  doAssert initScanner("4 1 4 4 2 1").readSeq(6, s => s.nextInt).countTable == expected
  doAssert initScanner("4 1 4 4 2 1").readSeq(6, s => s.nextInt).countTableDense(5) == @[0, 2, 1, 0, 3]
  doAssert initScanner("4 1 4 4 2 1").ints(6).countTable == expected
  doAssert "banana".countTable.iter.collect == @[('a', 3), ('b', 1), ('n', 2)]
  doAssert (0 ..< 3).countTable.total == 3
  proc open(a: openArray[int]): int = a.countTable.distinct + a.countTableDense(9).len
  doAssert open([3, 3, 4]) == 11 and open(a) == 12
  var calls = 0
  let once = (0 ..< 5).iter.map(x => (inc calls; x div 2)).countTable
  doAssert calls == 5 and once.iter.collect == @[(0, 2), (1, 2), (2, 1)]
  var it = [1, 1, 2, 3].iter
  doAssert it.take(2).countTable == [1, 1].countTable
  doAssert [3, 1, 3].countTable.iter.rev.map((k, c) => k * 10 + c).collect == @[32, 11]

proc dense() =
  let none0: seq[int] = @[]
  doAssert none0.countTableDense(0).len == 0 and none0.countTableDense(3) == @[0, 0, 0]
  doAssert [2, 0, 2, 2].countTableDense(3) == @[1, 0, 3] and [0].countTableDense(1) == @[1]
  doAssert [1'u8, 1].countTableDense(2) == @[0, 2]
  for (a, size) in [(@[0, 3], 3), (@[0], 0), (@[-1], 3), (none0, -1)]:
    doAssertRaises(AssertionDefect): discard a.countTableDense(size)

proc limits() =
  ## 総数が `int` の上限でも、古い回数を先に引くので溢れない。
  var t: SortedCountTable[int]
  for n in [high(int), high(int), 1, 0]:
    t.set(0, n)
    doAssert t.total == n and t.count(0) == n and t.len == ord(n != 0)
  doAssert t.insertIfAbsent(0, high(int) - 1)
  t.addAt(1, 1)
  t.set(0, high(int) - 1)
  doAssert t.total == high(int) and t.erase(0) == some(high(int) - 1) and t.total == 1
  t.set(0, high(int) - 1)
  doAssert t.mode == some((0, high(int) - 1))
  t.clear
  doAssert t.total == 0 and t == initSortedCountTable[int]()

proc solves() =
  proc anagram(s, t: string): bool = s.countTable == t.countTable
  doAssert anagram("listen", "silent") and not anagram("listen", "silenc") and anagram("", "")
  proc widest(a: seq[int]; k: int): int =
    var window: SortedCountTable[int]
    for i, x in a:
      window.add(x)
      if i >= k: window.remove(a[i - k])
      if i + 1 >= k: result = max(result, window.distinct)
  doAssert widest(@[1, 2, 1, 3, 3, 4], 3) == 3 and widest(@[5, 5, 5], 2) == 1
  proc pairs(a: seq[int]; m: int): int = a.countTableDense(m).iter.map(c => c * (c - 1) div 2).sum
  doAssert pairs(@[0, 1, 0, 0, 2, 1], 3) == 4 and pairs(@[], 3) == 0

proc randomOps(seed: int) =
  var r = initRand(seed)
  let keys = r.rand(1 .. 8)
  var t: SortedCountTable[int]
  var m: seq[int]
  for step in 0 ..< 60:
    let note = "seed=" & $seed & " step=" & $step
    let k = r.rand(keys - 1) - keys div 2
    case r.rand(3)
    of 0, 1:
      t.add(k)
      m.add k
    of 2:
      let times = r.rand(2)
      t.addMany(k, times)
      m.add newSeqWith(times, k)
    else:
      let i = m.find(k)
      doAssert t.remove(k) == (i >= 0), note
      if i >= 0: m.del(i)
    let entries = m.sorted.deduplicate(true).mapIt((it, m.count(it)))
    doAssert t.iter.collect == entries and t.total == m.len and t.distinct == entries.len, note
    doAssert t.count(k) == m.count(k) and t == m.countTable, note
    var best = none((int, int))
    for e in entries:
      if best.isNone or e[1] > best.get[1]: best = some(e)
    doAssert t.mode == best, note

proc randomDense(seed: int) =
  var r = initRand(seed)
  let size = r.rand(9)
  let a = if size == 0: @[] else: newSeqWith(r.rand(39), r.rand(size - 1))
  let sparse = a.countTable
  let counts = a.countTableDense(size)
  doAssert counts.len == size and counts.iter.sum == a.len, $seed
  for v, c in counts: doAssert c == sparse.count(v), $seed

proc large() =
  ## 50 万個の値の構築（疎は `0 .. 10^9`、密は `0 ..< n`）と全要素の `remove` を、それぞれ `limit` 以内に終える（release だけ）。
  const n = 500_000
  var r = initRand(150)
  let sparse = newSeqWith(n, r.rand(1_000_000_000))
  let dense = newSeqWith(n, r.rand(n - 1))
  template timed(name: string; body: untyped) =
    let start = getMonoTime()
    body
    let elapsed = getMonoTime() - start
    doAssert slow or elapsed < limit, name & " に " & $elapsed & " かかった"
  var t: SortedCountTable[int]
  timed("疎な表"): t = sparse.countTable
  doAssert t.total == n
  timed("密な表"): doAssert dense.countTableDense(n).iter.sum == n
  timed("remove"):
    for x in sparse: doAssert t.remove(x)
  doAssert t.isEmpty

fixedCases()
updates()
modes()
strings()
sources()
dense()
limits()
solves()
for seed in 1 .. 300: randomOps(seed)
for seed in 1 .. 200: randomDense(seed)
large()
echo "ok"
