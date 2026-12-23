import competition
import std/[algorithm, hashes, importutils, monotimes, random, sequtils, strutils, times]

const
  slow = defined(useMalloc)
  limit = initDuration(seconds = 5)

type
  Loud = object
    ## 複製の回数を数える値。
    id: int
    p: ref int
  Tagged = object
    ## 順序は `key` だけで決まる。
    key: int
    memo: string

var copies, compares: int

proc `=copy`(a: var Loud; b: Loud) =
  if a.p != b.p: inc copies
  a.id = b.id
  a.p = b.p
proc `=dup`(b: Loud): Loud =
  inc copies
  result.id = b.id
  result.p = b.p
proc loud(i: int): Loud =
  result.id = i
  new result.p

proc `<`(a, b: Tagged): bool =
  inc compares
  a.key < b.key
proc `==`(a, b: Tagged): bool = a.key == b.key
proc tagged(key: int; memo = ""): Tagged = Tagged(key: key, memo: memo)

proc toKey(T: typedesc[int]; i: int): int = i
proc toKey(T: typedesc[string]; i: int): string = "key-" & align($i, 6, '0')
proc toKey(T: typedesc[(int, string)]; i: int): (int, string) = (i div 3, "x" & $(i mod 3))
proc toValue(T: typedesc[int]; i: int): int = i
proc toValue(T: typedesc[seq[int]]; i: int): seq[int] = newSeqWith(i and 3, i)
proc toValue(T: typedesc[string]; i: int): string = "a long enough value: " & $i

proc place[K, V](m: seq[(K, V)]; key: K; after = false): int =
  ## 愚直解での境界の位置。
  proc order(x: (K, V); k: K): int = cmp(x[0], k)
  if after: m.upperBound(key, order) else: m.lowerBound(key, order)

proc checkEnds[I, T](it: I; expected: seq[T]; r: var Rand; note: string) =
  ## 両端から無作為に取り出しても、順に取り出した列と一致する。
  doAssert it.collect == expected, note
  doAssert it.rev.collect == expected.reversed, note
  doAssert it.count == expected.len, note
  doAssert it.rev.rev.collect == expected, note
  var c = it
  var b = it.rev
  var (i, j) = (0, expected.len)
  competitionSlot(x, I)
  for _ in 0 .. expected.len:
    if r.rand(1) == 0:
      let got = c.iterPull(x)
      doAssert got == (i < j), note
      if got:
        doAssert x == expected[i], note
        inc i
    else:
      let got = c.iterPullBack(x)
      doAssert got == (i < j), note
      if got:
        dec j
        doAssert x == expected[j], note
  doAssert c.collect == expected[i ..< j], note
  doAssert b.next == (if expected.len > 0: some(expected[^1]) else: none(T)), note

proc checkAll[K, V](t: SortedTable[K, V]; m: seq[(K, V)]; keys: int; r: var Rand; note: string) =
  doAssert t.len == m.len and t.isEmpty == (m.len == 0), note
  checkEnds(t.iter, m, r, note)
  doAssert t.entries.collect == m, note
  doAssert t.iter.enumerate.rev.collect == m.iter.enumerate.rev.collect, note
  doAssert t.first == m.iter.first and t.last == m.iter.last, note
  for i in -1 .. keys:
    let k = toKey(K, i)
    let at = m.place(k)
    let found = at < m.len and m[at][0] == k
    doAssert t.hasKey(k) == found, note
    doAssert t.lookup(k) == (if found: some(m[at][1]) else: none(V)), note
    if found: doAssert t[k] == m[at][1], note
  let i = r.rand(-1 .. keys)
  let (l, h) = (toKey(K, i), toKey(K, r.rand(i .. keys)))
  checkEnds(t.range(l, h), m[m.place(l) ..< m.place(h)], r, note)
  checkEnds(t.rangeFrom(l), m[m.place(l) .. ^1], r, note)
  checkEnds(t.rangeUntil(h), m[0 ..< m.place(h)], r, note)
  checkEnds(t.rangeThrough(h), m[0 ..< m.place(h, true)], r, note)
  doAssert t.range(l, l).count == 0, note
  if l < h: doAssertRaises(AssertionDefect): discard t.range(h, l)

proc randomOps(K, V: typedesc; seed, keys, steps: int) =
  var r = initRand(seed)
  var t: SortedTable[K, V]
  var m: seq[(K, V)]
  var bias = 6
  for step in 0 ..< steps:
    let note = "seed=" & $seed & " keys=" & $keys & " step=" & $step
    if step mod 200 == 0: bias = r.rand(2 .. 9)
    let i = r.rand(keys - 1)
    let k = toKey(K, i)
    let v = toValue(V, r.rand(1000))
    let at = m.place(k)
    let found = at < m.len and m[at][0] == k
    let old = if found: some(m[at][1]) else: none(V)
    if r.rand(10) < bias:
      case r.rand(3)
      of 0:
        doAssert t.insertIfAbsent(k, v) == not found, note
        if not found: m.insert((k, v), at)
      of 1:
        if found:
          var w = v
          swap(t[k], w)
          doAssert w == m[at][1], note
          m[at][1] = v
        else: doAssertRaises(AssertionDefect): discard t[k]
      else:
        t.set(k, v)
        if found: m[at][1] = v
        else: m.insert((k, v), at)
    else:
      case r.rand(9)
      of 0:
        let expected = m.iter.first
        doAssert t.popFirst == expected, note
        if m.len > 0: m.delete(0)
      of 1:
        let expected = m.iter.last
        doAssert t.popLast == expected, note
        if m.len > 0: discard m.pop
      else:
        doAssert t.erase(k) == old, note
        if found: m.delete(at)
    if r.rand(400) == 0:
      t.clear
      m.setLen(0)
    if step mod 37 == 0 or keys < 10: checkAll(t, m, keys, r, note)
    if step mod 101 == 0:
      var copy = t
      doAssert copy == t and copy.hash == t.hash and $copy == $t, note
      copy.set(k, toValue(V, 2001))
      doAssert copy != t and t.lookup(k) != some(toValue(V, 2001)), note
      copy.popFirst
      copy.popLast
      checkAll(t, m, keys, r, note)
      let rebuilt = m.iter.rev.collect(SortedTable)
      doAssert rebuilt == t and rebuilt.hash == t.hash, note

proc randomSets(seed, keys, steps: int) =
  var r = initRand(seed)
  var s: SortedSet[string]
  var m: seq[string]
  for step in 0 ..< steps:
    let note = "seed=" & $seed & " keys=" & $keys & " step=" & $step
    let k = toKey(string, r.rand(keys - 1))
    let at = m.iter.filter(x => x < k).count
    let found = k in m
    case r.rand(8)
    of 0 .. 2:
      s.set(k, true)
      if not found: m.insert(k, at)
    of 3:
      doAssert s.insertIfAbsent(k, true) == not found, note
      if not found: m.insert(k, at)
    of 4:
      doAssert not s.insertIfAbsent(k, false), note
    of 5:
      doAssert s.erase(k) == (if found: some(true) else: none(bool)), note
      if found: m.delete(at)
    of 6:
      s.set(k, false)
      if found: m.delete(at)
    of 7:
      doAssert s.popFirst == m.iter.first, note
      if m.len > 0: m.delete(0)
    else:
      doAssert s.popLast == m.iter.last, note
      if m.len > 0: discard m.pop
    if step mod 23 == 0:
      let (l, h) = block:
        let i = r.rand(-1 .. keys)
        (toKey(string, i), toKey(string, r.rand(i .. keys)))
      doAssert s.len == m.len and s.isEmpty == (m.len == 0), note
      checkEnds(s.iter, m, r, note)
      doAssert s.entries.collect == m.mapIt((it, true)), note
      doAssert s.entries.rev.collect == m.mapIt((it, true)).reversed, note
      checkEnds(s.range(l, h), m.filterIt(it >= l and it < h), r, note)
      checkEnds(s.rangeFrom(l), m.filterIt(it >= l), r, note)
      checkEnds(s.rangeUntil(h), m.filterIt(it < h), r, note)
      checkEnds(s.rangeThrough(h), m.filterIt(it <= h), r, note)
      doAssert s.first == m.iter.first and s.last == m.iter.last, note
      doAssert s.hasKey(l) == (l in m) and s.lookup(l) == (if l in m: some(true) else: none(bool)), note
      doAssert s == m.iter.rev.collect(SortedSet) and s.hash == m.iter.collect(SortedSet).hash, note
      if l < h: doAssertRaises(AssertionDefect): discard s.range(h, l)

proc emptyValues() =
  var t: SortedTable[int, string]
  var s: SortedSet[string]
  doAssert t == initSortedTable[int, string]() and s == initSortedSet[string]()
  for _ in 0 .. 1:
    doAssert t.len == 0 and t.isEmpty and s.len == 0 and s.isEmpty
    doAssert t.iter.collect.len == 0 and t.iter.rev.collect.len == 0 and s.iter.rev.first.isNone
    doAssert t.range(0, 0).count == 0 and t.range(-1, 9).count == 0 and t.rangeFrom(1).count == 0
    doAssert t.rangeUntil(1).rev.count == 0 and t.rangeThrough(1).count == 0
    doAssertRaises(AssertionDefect): discard t.range(1, 0)
    doAssert t.first.isNone and t.last.isNone and t.popFirst.isNone and t.popLast.isNone
    doAssert s.first.isNone and s.last.isNone and s.popFirst.isNone and s.popLast.isNone
    doAssert t.erase(1).isNone and s.erase("").isNone and t.lookup(0).isNone and not s.hasKey("")
    doAssert $t == "{:}" and $s == "{}"
    t.set(1, "a")
    s.set("", true)
    doAssert $t == "{1: \"a\"}" and $s == "{\"\"}" and s.hasKey("")
    doAssert t.first == t.last and t.erase(1) == some("a") and s.erase("") == some(true)
    t.set(2, "b")
    s.set("x", true)
    t.clear
    s.clear

proc boundaries() =
  ## 節の大きさの前後の要素数で、挿入と削除の順序を変えて全要素を確かめる。
  var r = initRand(150)
  for n in toSeq(1 .. 70) & @[127, 128, 129, 255, 256, 257, 511, 512, 513, 1023, 1024, 1025, 3000]:
    let asc = toSeq(0 ..< n)
    var mixed = asc
    r.shuffle(mixed)
    var edges: seq[int]
    for i in 0 ..< n: edges.add if i mod 2 == 0: i div 2 else: n - 1 - i div 2
    let orders = [asc, asc.reversed, mixed, edges, edges.reversed]
    for a, add in orders:
      var full: SortedTable[int, int]
      for k in add: full.set(k, k * 3)
      doAssert full.iter.map((k, _) => k).collect == asc, $n & " " & $a
      for d, del in orders:
        var t = full
        for i, k in del:
          doAssert t.erase(k) == some(k * 3), $(n, a, d, i)
          doAssert t.len == n - 1 - i
          if (n < 40 and i mod 3 == 0) or i mod 97 == 0:
            let rest = del[i + 1 .. ^1].sorted
            doAssert t.iter.map((k, _) => k).collect == rest, $(n, a, d, i)
            doAssert t.iter.rev.map((k, _) => k).collect == rest.reversed, $(n, a, d, i)
        doAssert t.isEmpty and full.len == n
        for k in add: t.set(k, k * 3)
        doAssert t == full

proc makeTable(n: int): SortedTable[string, seq[int]] =
  for i in 0 ..< n: result.set(toKey(string, i), @[i, i + 1])

proc makeSet(n: int): SortedSet[string] =
  for i in 0 ..< n: result.set(toKey(string, i), true)

proc ownedTable(n: int): auto = makeTable(n).iter
proc ownedRange(n: int): auto = makeSet(n).rangeFrom(toKey(string, 3)).rev

proc temporaries() =
  ## 一時的な値から作ったイテレータは、値を所有する。
  doAssert makeTable(100).iter.map((k, v) => v[1]).sum == 5050
  doAssert makeTable(100).iter.rev.first.get == (toKey(string, 99), @[99, 100])
  let it = makeTable(80).range(toKey(string, 10), toKey(string, 70))
  let other = it
  doAssert it.count == 60 and other.rev.first.get[1] == @[69, 70]
  doAssert makeSet(50).rangeThrough(toKey(string, 7)).rev.first.get == toKey(string, 7)
  doAssert makeSet(50).rangeUntil(toKey(string, 7)).last.get == toKey(string, 6)
  doAssert makeSet(50).entries.filter((k, b) => b).count == 50
  let kept = ownedTable(40)
  doAssert kept.map((_, v) => v[0]).sum == 780
  doAssert ownedRange(40).collect.len == 37
  doAssert (0 ..< 5).iter.flatMap(i => makeSet(i).iter).count == 10
  var step = makeTable(3).iter
  doAssert step.next.get[1] == @[0, 1] and step.collect.len == 2 and step.iterLen == 2

proc usage() =
  var t: SortedTable[int, int]
  for x in [5, 1, 9, 3]: t.addAt(x, x)
  t.addAt(5, 10)
  doAssert t[5] == 15 and $t == "{1: 1, 3: 3, 5: 15, 9: 9}"
  doAssert t.rangeFrom(4).first == some((5, 15)) and t.rangeThrough(4).rev.first == some((3, 3))
  doAssert t.rangeFrom(10).first.isNone and t.rangeThrough(0).rev.first.isNone
  doAssert t.range(low(int), high(int)).count == 4 and t.rangeThrough(high(int)).count == 4
  doAssert t.chminAt(5, 2) and not t.chminAt(5, 2) and t.chminAt(7, 0) and t[7] == 0
  doAssert t.chmaxAt(5, 4) and not t.chmaxAt(5, 4) and t.chmaxAt(8, -1) and t[8] == -1
  t[5] += 100
  doAssert t.lookup(5) == some(104)
  var seen: seq[int]
  for (k, v) in t.range(3, 8): seen.add k * 1000 + v
  doAssert seen == @[3003, 5104, 7000]
  var lists: SortedTable[string, seq[int]]
  for i in 0 .. 9:
    lists.insertIfAbsent($(i mod 3), @[])
    lists[$(i mod 3)].add i
  doAssert $lists == """{"0": @[0, 3, 6, 9], "1": @[1, 4, 7], "2": @[2, 5, 8]}"""
  ## 値も表・集合なら、挿入の順序によらず中身で比べる。
  var x, y: SortedTable[int, SortedSet[int]]
  for i in 0 ..< 100:
    x.insertIfAbsent(i mod 3, initSortedSet[int]())
    x[i mod 3].set(i, true)
    y.insertIfAbsent((99 - i) mod 3, initSortedSet[int]())
    y[(99 - i) mod 3].set(99 - i, true)
  doAssert x == y and x.hash == y.hash
  y[1].erase(1)
  doAssert x != y and x[0] == y[0]
  let s = [3, 1, 2, 3, 1].iter.collect(SortedSet)
  doAssert $s == "{1, 2, 3}"
  doAssert [(2, 'a'), (1, 'b'), (2, 'c')].iter.collect(SortedTable).iter.collect == @[(1, 'b'), (2, 'c')]
  doAssert "banana".iter.collect(SortedSet).iter.collect(string) == "abn"
  doAssert (0 ..< 5).iter.map(i => (i, $i)).collect(SortedTable)[3] == "3"
  doAssert empty(int).collect(SortedSet).isEmpty
  ## 空の組を値に持つ表と、それを包む集合は別の型として働く
  var units: SortedTable[int, tuple[]]
  units.set(4, ())
  doAssert units.iter.collect == @[(4, ())] and units.first == some((4, ()))
  var f: SortedTable[int, float]
  f.set(0, 1.0)
  doAssert not f.chminAt(0, NaN) and not f.chmaxAt(0, NaN) and f[0] == 1.0
  f.set(0, NaN)
  doAssert not f.chminAt(0, 1.0) and not f.chmaxAt(0, 1.0) and f[0] != f[0]
  var nested: SortedTable[int, SortedSet[int]]
  for i in 0 ..< 200:
    nested.insertIfAbsent(i mod 50, initSortedSet[int]())
    nested[i mod 50].set(i, true)
  let before = nested
  nested[0].clear
  doAssert before[0].len == 4 and nested[0].isEmpty and before != nested
  doAssert before.iter.flatMap((_, s) => s.iter).sum == 19900

proc equivalentKeys() =
  var t: SortedTable[Tagged, int]
  t.set(tagged(3, "first"), 1)
  t.set(tagged(3, "other"), 2)
  doAssert not t.insertIfAbsent(tagged(3, "ignored"), 5)
  t.addAt(tagged(3, "ignored"), 5)
  t.chmaxAt(tagged(3, "ignored"), 9)
  doAssert t.first.get[0].memo == "first" and t[tagged(3)] == 9
  doAssert t.erase(tagged(3)) == some(9)
  t.set(tagged(3, "new"), 1)
  doAssert t.first.get[0].memo == "new"
  var s: SortedSet[Tagged]
  s.set(tagged(1, "a"), true)
  s.set(tagged(1, "b"), true)
  doAssert s.len == 1 and s.first.get.memo == "a"

proc comparisons() =
  ## 1 回の操作の比較は、葉と枝の二分探索と一致の確認だけ。
  var r = initRand(7)
  var t: SortedTable[Tagged, int]
  const n = 100_000
  var most = 0
  template counted(body: untyped) =
    compares = 0
    body
    most = max(most, compares)
  var keys = toSeq(0 ..< n)
  r.shuffle(keys)
  for k in keys: counted(t.set(tagged(k), k))
  for k in keys: counted(doAssert t[tagged(k)] == k)
  for k in keys: (counted do: discard t.rangeFrom(tagged(k)))
  counted(doAssert t.iter.count == n)
  for k in keys: counted(t.erase(tagged(k)))
  doAssert most <= 27, $most

proc copyCounts() =
  var t: SortedTable[int, Loud]
  copies = 0
  for i in 0 ..< 1000: t.set(i * 7919 mod 1000, loud(i))
  for i in 0 ..< 1000: t.set(i, loud(i))
  doAssert t.iter.map((_, v) => v.id).sum == 499500
  doAssert t.iter.rev.filter((k, v) => v.id >= 0).count == 1000
  doAssert t.range(3, 500).map((_, v) => v.id).max == some(499)
  doAssert t[5].id == 5
  for i in 0 ..< 500: doAssert t.erase(i * 2).get.id == i * 2
  while t.len > 0: doAssert t.popFirst.get[1].id > 0
  doAssert copies == 0, $copies
  t = (0 ..< 100).iter.map(i => (i, loud(i))).collect(SortedTable)
  doAssert copies == 0, $copies
  doAssert t.last.get[1].id == 99 and copies == 1
  copies = 0
  let u = t
  doAssert copies == 100 and u.len + t.len == 200

proc large() =
  ## 100 万個の挿入・検索・区間・走査・削除を、それぞれ `limit` 以内に終える。ASan では 10 万個とし、時間は確かめない。
  const n = if slow: 100_000 else: 1_000_000
  var r = initRand(150)
  var keys = toSeq(0 ..< n)
  template timed(name: string; body: untyped) =
    let start = getMonoTime()
    body
    let elapsed = getMonoTime() - start
    doAssert slow or elapsed < limit, name & " に " & $elapsed & " かかった"
  for order in 0 .. 2:
    if order == 1: keys.reverse
    elif order == 2: r.shuffle(keys)
    var t: SortedTable[int, int]
    timed("挿入"):
      for k in keys: t.set(k * 2, k)
    doAssert t.len == n
    timed("検索"):
      for k in keys: doAssert t[k * 2] == k and not t.hasKey(k * 2 + 1)
    timed("区間"):
      for k in keys:
        let x = t.rangeFrom(k * 2 - 1).first.get
        doAssert x == (k * 2, k)
    timed("走査"): doAssert t.iter.map((_, v) => v).sum == n * (n - 1) div 2
    timed("逆順の走査"): doAssert t.iter.rev.map((_, v) => v).sum == n * (n - 1) div 2
    timed("削除"):
      for k in keys: doAssert t.erase(k * 2).isSome
    doAssert t.isEmpty

proc reusesNodes() =
  ## 挿入と削除を繰り返しても、空いた節を使い回して節の数が増え続けない。
  privateAccess(SortedTable)
  const n = 20_000
  var t: SortedTable[int, int]
  var leaves, inners: int
  for round in 0 ..< 12:
    for i in 0 ..< n: t.set(i, i)
    if round == 1: (leaves, inners) = (t.leaves.len, t.inners.len)
    for i in 100 ..< n: discard t.erase(i)
    doAssert t.len == 100
  doAssert leaves > 500 and inners > 20, $(leaves, inners)
  doAssert t.leaves.len <= leaves + 2 and t.inners.len <= inners + 2, $(t.leaves.len, t.inners.len)

emptyValues()
usage()
equivalentKeys()
temporaries()
boundaries()
for seed in 1 .. 20:
  randomOps(int, int, seed, 4, 300)
  randomOps(int, seq[int], seed, 60, 1000)
  randomOps(string, string, seed, 300, 2000)
  randomOps((int, string), int, seed, 1200, 4000)
  randomSets(seed, 5, 300)
  randomSets(seed, 400, 2000)
comparisons()
copyCounts()
reusesNodes()
large()
echo "ok"
