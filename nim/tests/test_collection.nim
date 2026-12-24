import competition
import std/[algorithm, hashes, random, sequtils, sets, tables]

type
  Key = object
    ## 等しさ・順序・ハッシュは `id` だけで決まる。
    id: int
    memo: string
  Opaque = object
    ## 演算を持たない値。
    x: int
  Counted = object
    x: int
  ReadOnly = object
    x: int

var calls: int

proc `==`(a, b: Key): bool = a.id == b.id
proc `<`(a, b: Key): bool = a.id < b.id
proc hash(a: Key): Hash = hash(a.id)
proc key(id: int; memo: string): Key = Key(id: id, memo: memo)

proc `+=`(a: var Counted; b: Counted) =
  inc calls
  a.x += b.x
proc `<`(a, b: Counted): bool =
  inc calls
  a.x < b.x

proc lookup(a: ReadOnly; k: string): Option[int] =
  if k == "key": result = some(a.x)

proc check[C, T](a: C; expected: seq[Option[T]]; ordered: bool; note = "") =
  let pairs = expected.iter.enumerate.filterMap((k, v) => (if v.isSome: some((k, v.get)) else: none((int, T)))).collect
  doAssert a.len == pairs.len and a.isEmpty == (pairs.len == 0), note
  for k in toSeq(-1 .. expected.len) & @[low(int), high(int)]:
    let v = if k in 0 ..< expected.len: expected[k] else: none(T)
    doAssert a.lookup(k) == v and a.hasKey(k) == v.isSome, note & " key=" & $k
  var found = a.entries.collect
  if not ordered: found.sort
  doAssert found == pairs, note

proc update[C](a: var C; old: var Option[int]; op, k, v: int; note: string) =
  case op
  of 0:
    a.set(k, v)
    old = some(v)
  of 1:
    a.addAt(k, v)
    old = some(old.get(0) + v)
  of 2:
    let better = old.isNone or v < old.get
    doAssert a.chminAt(k, v) == better, note
    if better: old = some(v)
  else:
    let better = old.isNone or v > old.get
    doAssert a.chmaxAt(k, v) == better, note
    if better: old = some(v)

proc mapContract[C](t: typedesc[C]; ordered: bool; seed: int) =
  var r = initRand(seed)
  var a: C
  var m = newSeq[Option[int]](8)
  check(a, m, ordered)
  for op in 0 .. 3:
    for _ in 0 .. 1:
      update(a, m[op], op, op, 0, "")
      check(a, m, ordered)
  for step in 0 ..< 500:
    let (op, k, v) = (r.rand(12), r.rand(7), r.rand(-5 .. 5))
    let note = $C & " seed=" & $seed & " step=" & $step & " " & $(op, k, v)
    case op
    of 0 .. 7: update(a, m[k], op mod 4, k, v, note)
    of 8, 9:
      doAssert a.insertIfAbsent(k, v) == m[k].isNone, note
      if m[k].isNone: m[k] = some(v)
    of 10, 11:
      doAssert a.erase(k) == m[k], note
      m[k] = none(int)
    else:
      a.clear
      m = newSeq[Option[int]](8)
    check(a, m, ordered, note)

proc rowContract(a: var openArray[int]; seed: int) =
  var r = initRand(seed)
  var m = newSeqWith(8, some(0))
  for step in 0 ..< 500:
    let (op, k, v) = (r.rand(12), r.rand(7), r.rand(-5 .. 5))
    let note = "seed=" & $seed & " step=" & $step & " " & $(op, k, v)
    if op < 12: update(a, m[k], op mod 4, k, v, note)
    else:
      a.swap(k, 7 - k)
      swap(m[k], m[7 - k])
    doAssert a.entries.collect == m.iter.map(x => x.get).enumerate.collect, note
    doAssert a.len == 8 and not a.isEmpty, note
    for i in -1 .. 8:
      doAssert a.hasKey(i) == (i in 0 .. 7) and a.lookup(i) == (if i in 0 .. 7: m[i] else: none(int)), note

proc assignments(seed: int) =
  ## 集合・回数表への代入を、同じ操作をした列と比べる。
  var r = initRand(seed)
  var hashed: HashSet[int]
  var tree: SortedSet[int]
  var counts: SortedCountTable[int]
  var bits = newSeq[bool](8)
  var dense = newSeq[int](8)
  var steps = @[(0, 0), (0, 1), (7, 2), (0, 0), (0, 1)]
  for _ in 0 ..< 500: steps.add (r.rand(7), r.rand(5))
  for (k, v) in steps:
    for _ in 0 .. 1:
      hashed.set(k, v != 0)
      tree.set(k, v != 0)
      bits.set(k, v != 0)
      counts.set(k, v)
      dense.set(k, v)
      let note = "seed=" & $seed & " " & $(k, v)
      let present = bits.mapIt(if it: some(true) else: none(bool))
      check(hashed, present, false, note)
      check(tree, present, true, note)
      check(bits, bits.mapIt(some(it)), true, note)
      check(counts, dense.mapIt(if it != 0: some(it) else: none(int)), true, note)
      check(dense, dense.mapIt(some(it)), true, note)
      doAssert counts.total == dense.iter.sum and counts.distinct == bits.count(true), note

proc mixedCounts(seed: int) =
  var r = initRand(seed)
  var counts: SortedCountTable[int]
  var m = newSeq[int](8)
  for step in 0 ..< 1000:
    let (op, k, v) = (r.rand(12), r.rand(7), r.rand(5))
    let note = "seed=" & $seed & " step=" & $step & " " & $(op, k, v)
    case op
    of 0 .. 2:
      counts.set(k, v)
      m[k] = v
    of 3:
      counts.add(k)
      m[k] += 1
    of 4:
      counts.addMany(k, v)
      m[k] += v
    of 5:
      doAssert counts.remove(k) == (m[k] != 0), note
      m[k] = max(m[k] - 1, 0)
    of 6 .. 8:
      counts.addAt(k, v)
      m[k] += v
    of 9:
      doAssert counts.insertIfAbsent(k, v) == (m[k] == 0 and v != 0), note
      if m[k] == 0: m[k] = v
    of 10, 11:
      doAssert counts.erase(k) == (if m[k] != 0: some(m[k]) else: none(int)), note
      m[k] = 0
    else:
      counts.clear
      m = newSeq[int](8)
    check(counts, m.mapIt(if it != 0: some(it) else: none(int)), true, note)
    let pairs = m.iter.enumerate.filter((_, x) => x != 0).collect
    for i in 0 .. 7: doAssert counts.count(i) == m[i], note
    doAssert counts.total == m.iter.sum and counts.distinct == pairs.len, note
    doAssert counts.iter.collect == pairs and counts.iter.rev.collect == pairs.reversed, note
    doAssert counts.mode == pairs.iter.minByKey((_, c) => -c), note
    let rebuilt = pairs.iter.flatMap((k, c) => repeat(k).take(c)).countTable
    doAssert counts == rebuilt and counts.hash == rebuilt.hash, note

proc everySlot() =
  ## 内部の配列のどの位置にあるキーも扱える。Nim 2.2.4 の `withValue` は、変更しない `Table` の先頭の位置を見落とす。
  var t: Table[int, int]
  for i in 0 ..< 1000: t.set(i, i + 1)
  let fixed = t
  for i in 0 ..< 1000:
    doAssert fixed.lookup(i) == some(i + 1) and t.lookup(i) == some(i + 1), $i
    t.addAt(i, 1)
    doAssert t.chminAt(i, i) and t.chmaxAt(i, i + 9) and not t.insertIfAbsent(i, 0), $i
    doAssert t.lookup(i) == some(i + 9) and t.erase(i) == some(i + 9) and t.lookup(i).isNone, $i
  for n in 1 .. 400:
    var u: Table[int, int]
    for i in 0 ..< n: u[i * 7] = i
    let fixed = u
    for i in 0 ..< n: doAssert fixed.lookup(i * 7) == some(i), $(n, i)
  let s = (0 ..< 1000).iter.collect(HashSet)
  for i in 0 ..< 1000: doAssert s.lookup(i) == some(true), $i

proc registration() =
  proc cycle[C, T](t: typedesc[C]; absent, value: T; registers, ordered: bool) =
    var a: C
    for _ in 0 .. 1:
      a.clear
      check(a, @[none(T)], ordered)
      doAssert a.insertIfAbsent(0, absent) == registers
      check(a, @[if registers: some(absent) else: none(T)], ordered)
      doAssert a.erase(0) == (if registers: some(absent) else: none(T))
      doAssert a.insertIfAbsent(0, value) and not a.insertIfAbsent(0, absent)
      check(a, @[some(value)], ordered)
      doAssert a.erase(0) == some(value) and a.erase(0).isNone
      for v in [absent, value, absent]:
        for _ in 0 .. 1:
          a.set(0, v)
          check(a, @[if registers or v != absent: some(v) else: none(T)], ordered)
      a.clear
      check(a, @[none(T)], ordered)
      a.set(0, value)
  cycle(HashSet[int], false, true, false, false)
  cycle(SortedSet[int], false, true, false, true)
  cycle(Table[int, bool], false, true, true, false)
  cycle(SortedTable[int, bool], false, true, true, true)
  cycle(Table[int, int], 0, 3, true, false)
  cycle(SortedTable[int, int], 0, 3, true, true)
  cycle(SortedCountTable[int], 0, 3, false, true)

proc rows() =
  ## 列の伸縮と交換を、直接の操作と比べる。
  var a: seq[int]
  for _ in 0 .. 1:
    a.add 2
    a.add 3
    a.insertAt(0, 1)
    a.insertAt(2, 9)
    a.insertAt(4, 7)
    doAssert a == @[1, 2, 9, 3, 7]
    a.swap(0, 4)
    a.swap(1, 1)
    doAssert a == @[7, 2, 9, 3, 1]
    toOpenArray(a, 1, 3).swap(0, 2)
    doAssert a == @[7, 3, 9, 2, 1]
    doAssert a.removeAt(4) == 1 and a.removeAt(0) == 7 and a.removeAt(1) == 9 and a == @[3, 2]
    doAssert a.pop == 2
    a.clear
    doAssert a.isEmpty
  var (x, y) = (1, 2)
  swap(x, y)
  doAssert (x, y) == (2, 1)
  var words = @["a", "bb"]
  words.insertAt(1, "ccc")
  doAssert words.removeAt(0) == "a" and words == @["ccc", "bb"]
  ## 要素を値に使っても壊れない
  words.insertAt(0, words[1])
  words.set(1, words[2])
  doAssert words == @["bb", "bb", "bb"]

proc `+=`(a: var string; b: string) = a.add b

proc heapValues() =
  ## 別途確保する領域を持つキー・値。asan で漏れと二重解放も確かめる。
  let yes = calls >= 0
  for i in 0 ..< 3:
    var (s, u) = (initHashSet[string](), initSortedSet[string]())
    let k = "a key that needs the heap " & $i
    doAssert not s.insertIfAbsent(k & "", not yes) and not u.insertIfAbsent(k & "", not yes) and s.len == 0 and u.len == 0
    doAssert s.insertIfAbsent(k & "", yes) and not s.insertIfAbsent(k & "", yes) and k in s
    doAssert u.insertIfAbsent(k & "", yes) and not u.insertIfAbsent(k & "", yes) and u.hasKey(k)
  var words = @["first word on the heap", "second word on the heap"]
  words.swap(1, 1)
  doAssert words == @["first word on the heap", "second word on the heap"]
  var t: Table[int, string]
  t.addAt(1, "middle value on the heap")
  t.addAt(1, ", appended")
  doAssert t[1] == "middle value on the heap, appended"
  doAssert not t.chminAt(1, "z" & t[1]) and t.chminAt(1, "a small value on the heap") and t[1] == "a small value on the heap"
  doAssert not t.chmaxAt(1, "a" & "") and t.chmaxAt(1, "z large value on the heap") and t[1] == "z large value on the heap"
  doAssert t.chminAt(2, "new") and t.chmaxAt(3, "new") and t.len == 3

proc bounds() =
  template fails(body: untyped) =
    let before = a
    doAssertRaises(Defect): body
    doAssert a == before
  for n in [0, 1, 3]:
    var a = newSeqWith(n, 1)
    for k in [n, -1, high(int), low(int)]:
      fails: a.set(k, 2)
      fails: a.addAt(k, 2)
      fails: a.chminAt(k, 0)
      fails: a.chmaxAt(k, 2)
      fails: a.removeAt(k)
      fails: a.swap(k, k)
      fails: a.swap(0, k)
      fails: a.swap(k, 0)
      doAssert a.lookup(k).isNone and not a.hasKey(k)
      if k != n: fails: a.insertAt(k, 2)

proc keysAndValues() =
  proc retained[C, V](t: typedesc[C]; v: V) =
    var a: C
    a.set(key(3, "first"), v)
    a.set(key(3, "other"), v)
    doAssert not a.insertIfAbsent(key(3, "ignored"), v)
    doAssert a.entries.first.get[0].memo == "first"
    doAssert a.lookup(key(3, "query")) == some(v)
    doAssert a.erase(key(3, "erase")).isSome
    a.set(key(3, "new"), v)
    doAssert a.entries.first.get[0].memo == "new"
  retained(Table[Key, int], 2)
  retained(SortedTable[Key, int], 2)
  retained(HashSet[Key], true)
  retained(SortedSet[Key], true)
  retained(SortedCountTable[Key], 3)
  var a = @[Opaque(x: 1)]
  a.set(0, Opaque(x: 2))
  var t: Table[int, Opaque]
  t.set(1, Opaque(x: 3))
  var s: SortedTable[int, Opaque]
  s.set(1, Opaque(x: 4))
  doAssert a.lookup(0).get.x == 2 and t.lookup(1).get.x == 3 and s.lookup(1).get.x == 4
  proc read[C](a: C): int = a.lookup("key").get
  doAssert ReadOnly(x: 7).read == 7 and {"key": 8}.toTable.read == 8
  proc floats[C](a: var C) =
    a.set(0, 1.0)
    doAssert not a.chminAt(0, NaN) and not a.chmaxAt(0, NaN) and a.lookup(0) == some(1.0)
    a.set(0, NaN)
    doAssert not a.chminAt(0, 1.0) and not a.chmaxAt(0, 1.0)
  var (f, g, h) = (@[0.0], Table[int, float](), SortedTable[int, float]())
  floats f
  floats g
  floats h

proc oneOperation() =
  ## 登録済みの値への更新は、`+=` か `<` を 1 回だけ呼ぶ。
  proc test[C](a: var C; isMap: bool) =
    calls = 0
    if isMap:
      a.addAt(0, Counted(x: 0))
      doAssert a.chminAt(1, Counted(x: 0)) and a.chmaxAt(2, Counted(x: 0)) and calls == 0
    a.addAt(0, Counted(x: 2))
    doAssert calls == 1
    for (v, expected) in [(2, false), (1, true)]:
      calls = 0
      doAssert a.chminAt(0, Counted(x: v)) == expected and calls == 1
    for (v, expected) in [(1, false), (3, true)]:
      calls = 0
      doAssert a.chmaxAt(0, Counted(x: v)) == expected and calls == 1
  var (a, t, s) = (@[Counted()], Table[int, Counted](), SortedTable[int, Counted]())
  test(a, false)
  test(t, true)
  test(s, true)

proc entrySources() =
  let a = @["x", "y"]
  doAssert a.entries.collect == @[(0, "x"), (1, "y")] and a.entries.rev.first.get == (1, "y")
  doAssert @["x", "y"].entries.map((i, s) => s & $i).collect == @["x0", "y1"]
  doAssert ["p", "q", "r", "s"].entries.count == 4
  doAssert [3, 4].toHashSet.entries.map((k, b) => (doAssert b; k)).sum == 7
  doAssert {"a": @[1, 2]}.toTable.entries.map((k, v) => v.len).sum == 2
  var none0: seq[int]
  doAssert none0.entries.first.isNone and none0.isEmpty
  doAssert (0 ..< 3).iter.collect.lookup(2) == some(2)

template unsupported(T: typedesc; name: untyped; args: varargs[untyped]) =
  block:
    var a {.inject, used.}: T
    doAssert not compiles(a.name(args)), $T & " " & astToStr(name)

proc unsupportedOperations() =
  ## 対応表の「—」は使えない。
  unsupported(HashSet[int], addAt, 1, 1)
  unsupported(SortedSet[int], addAt, 1, 1)
  unsupported(HashSet[int], chminAt, 1, 1)
  unsupported(SortedSet[int], chmaxAt, 1, 1)
  unsupported(SortedCountTable[int], chminAt, 1, 1)
  unsupported(SortedCountTable[int], chmaxAt, 1, 1)
  unsupported(Table[int, int], swap, 0, 1)
  unsupported(SortedTable[int, int], swap, 0, 1)
  unsupported(HashSet[int], swap, 0, 1)
  unsupported(SortedSet[int], swap, 0, 1)
  unsupported(SortedCountTable[int], swap, 0, 1)
  unsupported(seq[int], insertIfAbsent, 0, 1)
  unsupported(seq[int], erase, 0)
  unsupported(array[3, int], clear)
  unsupported(array[3, int], insertAt, 0, 1)
  unsupported(array[3, int], removeAt, 0)
  unsupported(Table[int, int], insertAt, 0, 1)
  unsupported(SortedTable[int, int], removeAt, 0)
  unsupported(seq[Opaque], addAt, 0, Opaque())
  unsupported(seq[Opaque], chminAt, 0, Opaque())
  unsupported(Table[int, Opaque], addAt, 0, Opaque())
  unsupported(SortedTable[int, Opaque], chmaxAt, 0, Opaque())
  ## 同じ書き方で、対応する組はコンパイルできる
  var a: seq[int]
  var t: SortedTable[int, int]
  doAssert compiles(a.addAt(0, 1)) and compiles(a.chminAt(0, 1)) and compiles(a.swap(0, 1)) and compiles(a.clear)
  doAssert compiles(t.addAt(0, 1)) and compiles(t.chmaxAt(0, 1)) and compiles(t.erase(0)) and compiles(a.removeAt(0))

for seed in 1 .. 10:
  mapContract(Table[int, int], false, seed)
  mapContract(SortedTable[int, int], true, seed)
  var a = newSeq[int](8)
  rowContract(a, seed)
  var b: array[10, int]
  rowContract(toOpenArray(b, 1, 8), seed)
  doAssert b[0] == 0 and b[9] == 0
  assignments(seed)
  mixedCounts(seed)
everySlot()
registration()
rows()
heapValues()
bounds()
keysAndValues()
oneOperation()
entrySources()
unsupportedOperations()
echo "ok"
