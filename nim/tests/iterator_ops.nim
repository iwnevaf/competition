import competition
import std/[algorithm, deques, hashes, math, options, sequtils, sets, strutils, sugar, tables]

template check(cond: untyped) = doAssert cond, astToStr(cond)

type
  Countdown = object
    n: int
  Bag = object
    data: seq[int]
  Crate = object
    data: seq[int]
    tag: string

proc next(it: var Countdown): Option[int] =
  if it.n > 0:
    result = some(it.n)
    dec it.n

proc crateView(c: Crate): auto = c.data.iter

template iter(c: Crate): untyped = iterFrom(c, crateView)

proc crateOf(xs: varargs[int]): Crate = Crate(data: @xs, tag: "temporary")

template iter(b: Bag): untyped = b.data.iter

proc bagOf(xs: varargs[int]): Bag = Bag(data: @xs)

type Mod7 = object
  v: int
proc `+`(a, b: Mod7): Mod7 = Mod7(v: (a.v + b.v) mod 7)
proc `*`(a, b: Mod7): Mod7 = Mod7(v: a.v * b.v mod 7)
proc `==`(a, b: Mod7): bool = (a.v - b.v) mod 7 == 0
proc zero(t: typedesc[Mod7]): Mod7 = Mod7(v: 0)
proc one(t: typedesc[Mod7]): Mod7 = Mod7(v: 1)

proc make(xs: varargs[int]): seq[int] = @xs

proc sources() =
  let a = @[3, 1, 2]
  var v = a
  let none0: seq[int] = @[]
  check a.iter.collect == a
  check v.iter.collect == a
  check make(3, 1, 2).iter.collect == a
  check none0.iter.collect == none0
  check make().iter.collect.len == 0
  check @[7].iter.collect == @[7]
  check [1, 2].iter.collect == @[1, 2]
  let small = [1, 2]
  let large = [1, 2, 3, 4, 5]
  let huge = newSeqWith(1000, 1)
  let strs = ["a", "b"]
  const table = [1, 2, 3, 4, 5]
  check small.iter.sum == 3 and large.iter.sum == 15 and huge.iter.sum == 1000 and table.iter.sum == 15
  check strs.iter.collect == @["a", "b"]
  check ["a", "b", "c", "d"].iter.collect(string) == "abcd"
  var e0: array[0, int]
  check e0.iter.count == 0
  proc view(x: openArray[int]): seq[int] = x.iter.collect
  check view([4, 5]) == @[4, 5] and view(a) == a and view([]) == none0
  check toOpenArray(a, 1, 2).iter.collect == @[1, 2]
  let s = "abc"
  check s.iter.rev.collect(string) == "cba" and "xyz".iter.collect == @['x', 'y', 'z'] and "".iter.count == 0
  check (s & "d").iter.count == 4
  check (0 ..< 3).iter.collect == @[0, 1, 2] and (0 .. 3).iter.collect == @[0, 1, 2, 3]
  check (0 ..< 0).iter.count == 0 and (5 .. 2).iter.count == 0
  check ('a' .. 'd').iter.collect(string) == "abcd"
  check (250'u8 .. 255'u8).iter.collect == @[250'u8, 251, 252, 253, 254, 255]
  check (high(int) - 1 .. high(int)).iter.collect == @[high(int) - 1, high(int)]
  check (low(int) .. low(int) + 1).iter.rev.collect == @[low(int) + 1, low(int)]
  check (high(uint64) - 1 .. high(uint64)).iter.rev.collect == @[high(uint64), high(uint64) - 1]
  check (low(int) .. high(int)).iter.take(2).collect == @[low(int), low(int) + 1]
  check (low(int) .. high(int)).iter.skip(5).first == some(low(int) + 5)
  check (-3'i32 .. -1'i32).iter.collect == @[-3'i32, -2, -1]
  let t = {1: "a", 2: "b", 3: "c"}.toTable
  check t.iter.collect.sorted == @[(1, "a"), (2, "b"), (3, "c")]
  check {1: "a"}.toTable.iter.collect == @[(1, "a")]
  check initTable[int, int]().iter.count == 0
  var uninit: Table[int, int]
  check uninit.iter.count == 0
  let hs = [1, 2, 3].toHashSet
  check hs.iter.sum == 6 and [4].toHashSet.iter.collect == @[4]
  var dq = [1, 2, 3].toDeque
  dq.addFirst 0
  discard dq.popLast
  check dq.iter.collect == @[0, 1, 2] and dq.iter.rev.collect == @[2, 1, 0]
  check initDeque[int]().iter.count == 0
  let o = some("x")
  let big = some((1, 2, 3, 4))
  check o.iter.collect == @["x"] and none(int).iter.count == 0 and some(5).iter.sum == 5
  check big.iter.collect == @[(1, 2, 3, 4)]
  check [1, 2].toDeque.iter.rev.collect == @[2, 1] and some((1, 2, 3, 4)).iter.count == 1
  check (0 ..< 3_000_000_000_000).iter.nth(5) == some(5)
  proc spans(n: Natural; m: int64; p: Positive): seq[int] =
    (0 ..< n).iter.chain(0 ..< m).chain(p .. p).chain(Natural(1) .. n).collect
  check spans(2, 1, 4) == @[0, 1, 0, 4, 1, 2]
  check (Natural(0) .. Natural(1)).iter.map(x => x - 1).collect == @[-1, 0]
  check (0 .. high(int)).iter.take(5).rev.collect == @[4, 3, 2, 1, 0]
  check (low(int) .. high(int)).iter.take(2).rev.collect == @[low(int) + 1, low(int)]
  check countFrom(0).stepBy(high(int) div 4).take(4).last == some(high(int) div 4 * 3)
  check countFrom(250'u8).stepBy(3).take(3).collect == @[250'u8, 253, 0]
  for i in iter(0 ..< 3).rev:
    check i == 2
    break
  check countFrom(3).take(3).collect == @[3, 4, 5]
  check once("q").collect == @["q"] and once(4).rev.collect == @[4] and empty(string).count == 0
  check repeat("z").take(3).collect(string) == "zzz"
  var c = 0
  check repeatWith(() => (c += 2; c)).take(3).collect == @[2, 4, 6]
  check c == 6
  c = 0
  check fromFn(() => (inc c; if c < 4: some(c) else: none(int))).collect == @[1, 2, 3]
  check successors(some(1), x => (if x < 50: some(x * 3) else: none(int))).collect == @[1, 3, 9, 27, 81]
  check successors(none(int), x => some(x)).count == 0
  check Countdown(n: 3).map(x => x * 2).collect == @[6, 4, 2]

proc slices() =
  let a = @[1, 2, 3, 4, 5]
  check a.windows(2).map(w => w[0] * w[1]).collect == @[2, 6, 12, 20]
  check a.windows(5).count == 1 and a.windows(6).count == 0
  check a.windows(6).rev.count == 0
  check a.windows(2).rev.map(w => w[0]).collect == @[4, 3, 2, 1]
  check a.chunks(2).map(c => c.iter.sum).collect == @[3, 7, 5]
  check a.chunks(2).map(c => c.sum).collect == @[3, 7, 5]
  check a.chunks(2).rev.map(c => c.len).collect == @[1, 2, 2]
  check a.chunks(9).map(c => c.collect).collect == @[a]
  check make().chunks(2).count == 0
  check make(1, 2, 3).windows(2).map(w => w.sum).collect == @[3, 5]
  check [1, 2, 3].windows(3).map(w => w.sum).collect == @[6]
  check "abcab".windows(2).filter(w => w == "ab").count == 2
  let w = a.chunks(3).first.get
  check w[^1] == 3 and $w == "[1, 2, 3]" and w == @[1, 2, 3] and w != @[1, 2] and w == [1, 2, 3].windows(3).first.get
  check @[1, 2, 1, 2].windows(2).collect(HashSet).len == 2 and hash(w) == hash(@[1, 2, 3].windows(3).first.get)
  check a.windows(2).map(w => w.collect).collect(HashSet).len == 4
  check a.windows(3).first.get.windows(2).count == 2
  doAssertRaises(AssertionDefect): discard a.windows(0).count
  doAssertRaises(AssertionDefect): discard a.chunks(0).count
  doAssertRaises(IndexDefect): discard a.windows(2).map(w => w[2]).count

proc jumps() =
  let huge = 0 ..< 4_000_000_000_000_000_000.int
  let n = 4_000_000_000_000_000_000.int
  let far = 3_000_000_000_000_000_000.int
  check huge.iter.nth(far) == some(far) and huge.iter.rev.nth(far) == some(n - 1 - far)
  check huge.iter.enumerate.rev.skip(far).first == some((n - 1 - far, n - 1 - far))
  check huge.iter.enumerate.rev.nth(far) == some((n - 1 - far, n - 1 - far))
  check huge.iter.enumerate.rev.stepBy(far).count == 2 and huge.iter.enumerate.stepBy(far).rev.count == 2
  check huge.iter.enumerate.take(3).rev.collect == @[(2, 2), (1, 1), (0, 0)]
  check huge.iter.skip(5).rev.nth(far) == some(n - 1 - far) and huge.iter.skip(5).skip(far).first == some(far + 5)
  check huge.iter.take(far).skip(far - 1).collect == @[far - 1]
  check huge.iter.take(far).rev.skip(far - 1).collect == @[0]
  check huge.iter.stepBy(2).nth(far div 2) == some(far) and huge.iter.stepBy(2).skip(far).first.isNone
  let a = @[1, 2, 3]
  doAssertRaises(AssertionDefect): discard a.iter.take(-1).count
  doAssertRaises(AssertionDefect): discard a.iter.skip(-1).count
  doAssertRaises(AssertionDefect): discard a.iter.nth(-1)

proc adapters() =
  let a = @[1, 2, 3, 4, 5, 6]
  let nested = @[@[1, 2], @[], @[3]]
  check a.iter.map(x => $x).collect == @["1", "2", "3", "4", "5", "6"]
  check a.iter.filter(x => x mod 2 == 0).collect == @[2, 4, 6]
  check a.iter.filterMap(x => (if x > 4: some($x) else: none(string))).collect == @["5", "6"]
  check nested.iter.flatMap(r => r.iter).collect == @[1, 2, 3]
  check nested.iter.flatMap(r => r).collect == @[1, 2, 3]
  check nested.iter.flatten.collect == @[1, 2, 3]
  check make(1, 2).iter.map(x => @[x, x]).flatten.collect == @[1, 1, 2, 2]
  check a.iter.flatMap(x => [x, -x]).take(3).collect == @[1, -1, 2]
  check a.iter.flatMap(x => some(x)).collect == a
  check @[some(1), none(int), some(3)].iter.flatten.collect == @[1, 3]
  check a.iter.map(x => some(x)).flatten.collect == a
  check a.iter.flatMap(x => (0 ..< x)).count == 21
  check a.iter.flatMap(x => {x: x}.toTable).map((k, v) => k + v).sum == 42
  check a.iter.flatMap(x => [x].toHashSet).sum == 21
  check a.iter.flatMap(x => bagOf(x, 1)).sum == 27
  check a.iter.flatMap(x => repeat(x).take(x)).count == 21
  check a.iter.enumerate.map((i, x) => i * x).sum == 70
  check a.iter.enumerate.rev.first == some((5, 6))
  check a.iter.zip("abc").collect == @[(1, 'a'), (2, 'b'), (3, 'c')]
  check a.iter.zip(countFrom(1)).all((x, y) => x == y)
  check a.iter.zip(@[7, 8]).rev.collect == @[(2, 8), (1, 7)]
  check @[7, 8].iter.zip(a).rev.collect == @[(8, 2), (7, 1)]
  check a.iter.take(2).chain(@[9]).chain(0 ..< 2).collect == @[1, 2, 9, 0, 1]
  check a.iter.take(2).chain(@[9]).rev.collect == @[9, 2, 1]
  check a.iter.rev.rev.collect == a
  check a.iter.map(x => x + 1).filter(x => x > 3).rev.collect == @[7, 6, 5, 4]
  check a.iter.take(0).count == 0 and a.iter.take(99).collect == a and a.iter.take(4).rev.collect == @[4, 3, 2, 1]
  check a.iter.skip(0).collect == a and a.iter.skip(99).count == 0 and a.iter.skip(4).rev.collect == @[6, 5]
  check a.iter.skip(99).rev.count == 0
  check a.iter.takeWhile(x => x < 3).collect == @[1, 2] and a.iter.skipWhile(x => x < 5).collect == @[5, 6]
  check a.iter.mapWhile(x => (if x < 3: some(x * x) else: none(int))).collect == @[1, 4]
  check a.iter.stepBy(1).collect == a and a.iter.stepBy(4).collect == @[1, 5] and a.iter.stepBy(99).collect == @[1]
  check a.iter.stepBy(4).rev.collect == @[5, 1] and a.iter.rev.stepBy(4).collect == @[6, 2]
  check (0 .. high(int)).iter.stepBy(high(int)).collect == @[0, high(int)]
  doAssertRaises(AssertionDefect): discard a.iter.stepBy(0).count
  check a.iter.scan(0, (st, x) => (st += x; some(st))).collect == @[1, 3, 6, 10, 15, 21]
  check a.iter.scan(0, (st, x) => (st += x; if st > 6: none(int) else: some(st))).collect == @[1, 3, 6]
  check a.iter.scan((0, 1), ((p, q), _) => (let r = p; p = q; q += r; some(r))).collect == @[0, 1, 1, 2, 3, 5]
  var seen: seq[int]
  check a.iter.inspect(x => seen.add(x)).take(2).sum == 3
  check seen == @[1, 2]
  check @[1, 2].iter.cycle.take(5).collect == @[1, 2, 1, 2, 1] and make().iter.cycle.count == 0
  var cy = @[1, 2].iter.cycle
  discard cy.next
  check cy.take(3).collect == @[2, 1, 2]
  var p = @["a", "b", "c"].iter.peekable
  check p.peek == some("a") and p.peek == some("a") and p.next == some("a")
  check p.nextIf(x => x == "c") == none(string)
  check p.nextIf(x => x == "b") == some("b")
  check p.peek == some("c") and p.collect == @["c"] and p.next == some("c")
  check p.peek.isNone and p.next.isNone and p.collect.len == 0
  var q = a.iter.map(x => $x).peekable
  check q.peek == some("1") and q.collect(string) == "123456" and q.peek == some("1")

proc terminals() =
  let a = @[3, 1, 2]
  let e: seq[int] = @[]
  check a.iter.sum == 6 and e.iter.sum == 0 and a.iter.product == 6 and e.iter.product == 1
  check @[0.5, 0.25].iter.sum == 0.75
  check a.iter.count == 3 and e.iter.count == 0
  check a.iter.min == some(1) and a.iter.max == some(3) and e.iter.min.isNone and e.iter.max.isNone
  let ties = @[(1, 'a'), (0, 'b'), (1, 'c'), (0, 'd')]
  check ties.iter.minByKey(t => t[0]) == some((0, 'b')) and ties.iter.maxByKey(t => t[0]) == some((1, 'c'))
  check ties.iter.minByKey((k, _) => k) == some((0, 'b'))
  check ties.iter.minBy((s, t) => cmp(s[0], t[0])) == some((0, 'b'))
  check ties.iter.maxBy((s, t) => cmp(s[0], t[0])) == some((1, 'c'))
  check ties.iter.maxBy((s, t) => cmp(t[0], s[0])) == some((0, 'd'))
  check ties.iter.maxBy(((x, _), (y, _)) => cmp(x, y)) == some((1, 'c'))
  check @["b", "a"].iter.min == some("a") and @["b", "a"].iter.map(x => x & "!").max == some("b!")
  check a.iter.fold(10, (acc, x) => acc - x) == 4 and e.iter.fold(10, (acc, x) => acc - x) == 10
  check a.iter.fold(0, max) == 3
  check a.iter.enumerate.fold(0, (acc, (i, x)) => acc + i * x) == 5
  check a.iter.fold("", (s, x) => s & $x) == "312"
  check a.iter.fold((0, 0, 0, 0), (t, x) => (t[1], t[2], t[3], (0 ..< 2).iter.map(i => x + t[3] * i).sum)) == (0, 6, 8, 12)
  check make(1, 2).iter.fold("", (s, x) => s & $x) == "12"
  block:
    let own = make(1, 2, 3)
    check own.iter.fold(own, (acc, x) => (var b = acc; b.add x; b)) == @[1, 2, 3, 1, 2, 3]
    let state = make(1, 2, 3)
    check state.iter.scan(state, (st, x) => (st.add x; some(st.len))).collect == @[4, 5, 6]
    let start = make(1, 2, 3)
    check start.iter.tryFold(start, (acc, x) => (var b = acc; b.add x; some(b))).get.len == 6
  check a.iter.tryFold(0, (acc, x) => (if x == 2: none(int) else: some(acc + x))).isNone
  check a.iter.tryFold(@[0], (acc, x) => some(acc & x)) == some(@[0, 3, 1, 2])
  check a.iter.reduce((x, y) => x * 10 + y) == some(312) and e.iter.reduce((x, y) => x).isNone
  check @["a", "b"].iter.reduce((x, y) => x & y) == some("ab")
  var s = 0
  a.iter.forEach(x => (s += x))
  a.iter.enumerate.forEach((i, x) => (if i > 0: s += x))
  check s == 9
  let words = @["apple pie", "fig", "watermelon"].iter.map(x => x & "!").collect
  check words.iter.reduce((x, y) => (if x.len >= y.len: x else: y)) == some("watermelon!")
  check words.iter.reduce((x, y) => y) == some("watermelon!")
  check words.iter.map(w => @[w]).reduce((x, y) => x & y) == some(words)
  check words.iter.map(w => (let r = new string; r[] = w; r)).reduce((x, y) => y).get[] == "watermelon!"
  check words.iter.fold("", (x, y) => (if x.len >= y.len: x else: y)) == "watermelon!"
  check words.iter.tryFold("", (x, y) => some(if x.len >= y.len: x else: y)) == some("watermelon!")
  proc unite(x: int): bool {.discardable.} =
    s += x
    true
  a.iter.forEach(x => unite(x))
  check s == 15
  a.iter.forEach(x => (s -= x; x.unite))
  check s == 15
  a.iter.forEach(x => (if x > 1: unite(x)))
  a.iter.forEach(x => (unite(x); s -= x))
  check s == 20
  s = 15
  check a.iter.all(x => x > 0) and not a.iter.all(x => x > 1) and e.iter.all(x => false)
  check a.iter.any(x => x == 2) and not e.iter.any(x => true)
  check a.iter.find(x => x < 3) == some(1) and a.iter.find(x => x > 9).isNone
  check a.iter.enumerate.find((i, x) => i == x) == some((1, 1))
  check a.iter.enumerate.find((_, x) => x == 2) == some((2, 2))
  check a.iter.find(x => (let y = x + s; y == 16)) == some(1)
  check a.iter.findMap(x => (if x < 3: some($x) else: none(string))) == some("1")
  check a.iter.position(x => x == 2) == some(2) and a.iter.position(x => x == 9).isNone
  check a.iter.last == some(2) and e.iter.last.isNone and a.iter.map(x => $x).last == some("2")
  check a.iter.nth(1) == some(1) and a.iter.nth(3).isNone and a.iter.map(x => x).nth(2) == some(2)
  check a.iter.partition(x => x > 1) == (@[3, 2], @[1])
  check a.iter.enumerate.unzip == (@[0, 1, 2], a)
  check a.iter.map(x => ($x, @[x])).unzip == (@["3", "1", "2"], @[@[3], @[1], @[2]])
  check a.iter.first == some(3) and e.iter.first.isNone
  check a.iter.collect(HashSet) == a.toHashSet and a.iter.collect(seq) == a
  check a.iter.enumerate.collect(Table) == {0: 3, 1: 1, 2: 2}.toTable
  check a.iter.map(x => (0, $x)).collect(Table) == {0: "2"}.toTable
  check a.iter.collect(Deque) == a.toDeque
  check @["ab", "c"].iter.collect(string) == "abc"
  var it = a.iter.map(x => x * 2)
  check it.next == some(6)
  let copy = it
  check it.next == some(2) and it.next == some(4) and it.next.isNone and it.next.isNone
  check copy.collect == @[2, 4] and copy.collect == @[2, 4]
  var total = 0
  for x in a.iter.map(x => x + 1): total += x
  for (i, x) in a.iter.enumerate: total += i * x
  for x in Countdown(n: 3): total += x
  for x in a.iter:
    if x == 1: continue
    if x == 2: break
    total += x
  check total == 9 + 5 + 6 + 3

proc laziness() =
  var log: seq[string]
  let a = @[1, 2, 3, 4]
  template note(s: string; v: untyped): untyped = (log.add(s & $x); v)
  proc took(expected: string) =
    check log.join(" ") == expected
    log.setLen 0
  let lazy = a.iter.map(x => note("m", x))
  took ""
  check lazy.filter(x => note("f", x mod 2 == 0)).take(1).sum == 2
  took "m1 f1 m2 f2"
  check a.iter.map(x => note("m", x)).any(x => note("a", x == 2))
  took "m1 a1 m2 a2"
  check not a.iter.map(x => note("m", x)).all(x => x < 2)
  took "m1 m2"
  check a.iter.map(x => note("m", x)).find(x => x == 2) == some(2)
  took "m1 m2"
  check a.iter.map(x => note("m", x)).position(x => x == 1) == some(0)
  took "m1"
  check a.iter.map(x => note("a", x)).zip(a.iter.take(1).map(x => note("b", x))).count == 1
  took "a1 b1 a2"
  check a.iter.map(x => note("a", x)).chain(a.iter.map(x => note("b", x))).take(5).count == 5
  took "a1 a2 a3 a4 b1"
  check a.iter.map(x => note("m", x)).skip(2).first == some(3)
  took "m1 m2 m3"
  check a.iter.map(x => note("m", x)).skip(2).collect == @[3, 4]
  took "m1 m2 m3 m4"
  check a.iter.map(x => note("m", x)).stepBy(2).take(1).count == 1
  took "m1"
  check a.iter.map(x => note("m", x)).stepBy(2).count == 2
  took "m1 m2 m3 m4"
  check a.iter.map(x => note("m", x)).takeWhile(x => note("t", x < 2)).count == 1
  took "m1 t1 m2 t2"
  check a.iter.skipWhile(x => note("s", x < 2)).count == 3
  took "s1 s2"
  check a.iter.take(2).flatMap(x => note("o", (0 ..< 2).iter.map(x => note("i", x)))).count == 4
  took "o1 i0 i1 o2 i0 i1"
  check a.iter.map(x => note("m", x)).rev.first == some(4)
  took "m4"
  check a.iter.minByKey(x => note("k", -x)) == some(4)
  took "k1 k2 k3 k4"
  check a.iter.map(x => note("m", x)).take(0).count == 0
  took ""
  check a.iter.tryFold(0, (acc, x) => note("t", if x == 2: none(int) else: some(acc))).isNone
  took "t1 t2"
  var p = a.iter.map(x => note("m", x)).peekable
  discard p.peek
  discard p.peek
  took "m1"
  check p.nextIf(x => note("n", x == 1)) == some(1)
  took "n1"
  check a.iter.take(3).map(x => note("m", x)).count == 3
  took "m1 m2 m3"

proc partial() =
  let a = @[1, 2, 3, 4, 5, 6, 7]
  template both(make: untyped) =
    let whole = make.collect
    var it = make
    for i in 0 .. whole.len:
      let copy = it
      check it.collect == whole[i .. ^1]
      var other = copy
      check it.next == (if i < whole.len: some(whole[i]) else: none(typeof(whole[0])))
      check copy.collect == whole[i .. ^1]
      check other.next == (if i < whole.len: some(whole[i]) else: none(typeof(whole[0])))
  both a.iter
  both (0 ..< 5).iter
  both a.iter.map(x => $x)
  both a.iter.filter(x => x mod 2 == 1)
  both a.iter.flatMap(x => (0 ..< x mod 3).iter.map(y => x * y))
  both a.iter.map(x => (x, x, x, x)).flatMap(t => (0 ..< 3).iter.map(y => t[0] * y))
  both a.iter.map(x => @[x, x + 1]).flatMap(r => r.iter.map(y => y * r.len))
  both a.iter.flatMap(x => (let t = @[x, x + 1]; (0 ..< 2).iter.map(i => t[i])))
  both a.chunks(2).flatten
  both a.iter.enumerate
  both a.iter.zip("abcd")
  both a.iter.take(2).chain(a)
  both a.iter.rev
  both a.iter.take(4)
  both a.iter.skip(3)
  both a.iter.stepBy(3)
  both a.iter.takeWhile(x => x < 4)
  both a.iter.skipWhile(x => x < 4)
  both a.iter.mapWhile(x => (if x < 4: some(@[x]) else: none(seq[int])))
  both a.iter.scan(@[0], (st, x) => (st.add x; some(st)))
  both a.iter.peekable
  both a.iter.map(x => @[x]).peekable
  both a.iter.cycle.take(17)
  both a.windows(3).map(w => w.sum)
  both {1: "a", 2: "b"}.toTable.iter
  both [1, 2, 3].toHashSet.iter
  both a.toDeque.iter
  both ["a", "b"].iter
  both Countdown(n: 4).map(x => x)
  both Countdown(n: 4)
  both make(1, 2, 3).iter
  both successors(some(1), x => (if x < 50: some(x * 3) else: none(int)))
  var pk = a.iter.peekable
  discard pk.next
  discard pk.peek
  let saved = pk
  check pk.next == some(2) and saved.collect == @[2, 3, 4, 5, 6, 7]

proc custom() =
  template it: untyped = Countdown(n: 4)
  check it.enumerate.collect == @[(0, 4), (1, 3), (2, 2), (3, 1)]
  check it.filter(x => x > 1).zip(it).chain(it.zip(it)).count == 7
  check it.peekable.skip(1).take(2).collect == @[3, 2]
  check it.stepBy(2).collect == @[4, 2] and it.cycle.take(6).last == some(3)
  check it.flatMap(x => Countdown(n: x)).count == 10
  check it.max == some(4) and it.min == some(1) and it.sum == 10 and it.fold(0, max) == 4
  check it.nth(2) == some(2) and it.first == some(4) and it.iter.partition(x => x > 2) == (@[4, 3], @[2, 1])
  check not compiles(it.rev)
  check it.takeWhile(x => x > 2).collect == @[4, 3] and it.skipWhile(x => x > 2).collect == @[2, 1]
  check it.scan(0, (st, x) => (st += x; some(st))).collect == @[4, 7, 9, 10]
  check it.mapWhile(x => (if x > 2: some($x) else: none(string))).collect == @["4", "3"]
  check it.filterMap(x => (if x > 2: some($x) else: none(string))).last == some("3")
  var seen = 0
  check it.inspect(x => (seen += x)).count == 4 and seen == 10
  it.forEach(x => (seen -= x))
  check seen == 0 and it.product == 24
  check it.tryFold(0, (acc, x) => some(acc + x)) == some(10) and it.reduce((x, y) => x - y) == some(-2)
  check it.enumerate.unzip == (@[0, 1, 2, 3], @[4, 3, 2, 1]) and it.map(x => @[x]).flatten.count == 4
  check it.minBy((x, y) => cmp(x, y)) == some(1) and it.maxBy((x, y) => cmp(x, y)) == some(4)
  check it.minByKey(x => -x) == some(4) and it.maxByKey(x => -x) == some(1)
  check it.all(x => x > 0) and it.any(x => x == 1) and it.find(x => x < 3) == some(2)
  check it.findMap(x => (if x < 3: some($x) else: none(string))) == some("2") and it.position(x => x == 1) == some(3)
  check it.skip(1).collect(HashSet) == [1, 2, 3].toHashSet and it.enumerate.collect(Table).len == 4
  check it.collect(Deque).len == 4 and it.map(x => $x).collect(string) == "4321"
  let c = Crate(data: @[1, 2, 3], tag: "a long enough object")
  check c.iter.rev.collect == @[3, 2, 1] and crateOf(1, 2).iter.map(x => x + 1).sum == 5
  check (0 ..< 3).iter.flatMap(x => crateOf(x, 1)).sum == 6 and c.iter.zip(crateOf(5, 6)).count == 2
  let b = bagOf(3, 4)
  check b.iter.rev.collect == @[4, 3] and bagOf(1, 2).iter.sum == 3

proc longRanges() =
  template defect(e: untyped) =
    var raised = false
    try: discard e
    except AssertionDefect: raised = true
    check raised
  let all = 0'u64 .. high(uint64)
  check (0 .. high(int)).iter.skip(5).take(3).rev.collect == @[7, 6, 5]
  check all.iter.skip(5).take(3).rev.collect == @[7'u64, 6, 5]
  check all.iter.take(0).rev.collect.len == 0
  check (0 .. high(int)).iter.skip(high(int)).rev.collect == @[high(int)]
  check (0 .. high(int)).iter.chain(@[1]).take(3).collect == @[0, 1, 2]
  var p = (0 .. high(int)).iter.peekable
  check p.peek == some(0) and p.take(3).collect == @[0, 1, 2]
  check all.iter.stepBy(3).skip(4_000_000_000_000_000_000).first == some(12_000_000_000_000_000_000'u64)
  check all.iter.map(x => x).skip(1).first == some(1'u64)
  let three = @[1, 2, 3]
  defect all.iter.map(x => x).take(2).rev.first
  defect all.iter.zip(three).rev.first
  defect all.iter.map(x => x).skip(5).take(3).rev.first
  defect all.iter.map(x => x).skip(5).rev.first
  defect all.iter.stepBy(2).rev.first
  defect (low(int) .. high(int)).iter.enumerate.rev.first
  defect all.iter.chain(all).take(3).rev.first

proc ends() =
  let a = @[1, 2, 3, 4, 5, 6, 7]
  check a.iter.enumerate.skip(5).stepBy(high(int)).collect == @[(5, 6)]
  check a.iter.enumerate.stepBy(3).skip(high(int)).collect.len == 0
  check a.iter.enumerate.skip(5).nth(high(int)).isNone
  check a.iter.enumerate.skip(1).skip(high(int)).collect.len == 0
  check a.chunks(high(int)).map(c => c.len).collect == @[7] and a.chunks(high(int)).rev.count == 1
  check make().chunks(3).count == 0 and a.chunks(3).collect.len == 3
  check (0 ..< 1_000_000_000_000).iter.stepBy(2).take(3).rev.collect == @[4, 2, 0]
  check (0 ..< 1_000_000_000_000).iter.stepBy(2).rev.skip(400_000_000_000).first == some(int(199_999_999_998'i64))
  check (0 ..< 1_000_000_000_000).iter.stepBy(2).zip(@[1, 2]).rev.collect == @[(2, 2), (0, 1)]
  for n in 0 .. 9:
    for w in 1 .. 4:
      for pulled in 0 .. 2:
        for k in 0 .. 11:
          var it = (0 ..< n).iter.stepBy(w)
          var expected: seq[int]
          for x in countup(0, n - 1, w): expected.add x
          for _ in 0 ..< pulled:
            discard it.next
            if expected.len > 0: expected.delete 0
          expected.setLen max(expected.len - k, 0)
          check it.rev.skip(k).rev.collect == expected
          check it.rev.skip(k).collect == expected.reversed
  check countFrom(high(int)).take(1).collect == @[high(int)]
  let (p, q) = (@[Mod7(v: 3), Mod7(v: 5)], @[Mod7(v: 10), Mod7(v: 5)])
  check p.iter == q.iter and p.iter == q and p.iter.sum.v == 1 and p.iter.product.v == 1
  check p.iter.take(0).sum.v == 0 and p.iter.take(0).product.v == 1
  let none = make()
  check none.iter.collect(HashSet).len == 0 and none.iter.collect(Deque).len == 0
  check none.iter.enumerate.collect(Table).len == 0 and none.iter.map(x => $x).collect(string) == ""
  var calls = 0
  check a.iter.filter(x => (inc calls; false)).cycle.count == 0 and calls == 7
  var c = a.iter.filter(x => (inc calls; false)).cycle
  check c.next.isNone and c.next.isNone and calls == 14
  var two = a.iter.take(2).cycle
  check two.next == some(1) and two.next == some(2) and two.next == some(1) and two.take(3).collect == @[2, 1, 2]
  var log = 0
  var f = (0 ..< 9).iter.mapWhile(x => (log += 1; if x mod 3 == 1: none(seq[int]) else: some(@[x]))).flatten
  check f.next == some(0) and f.next.isNone and f.next.isNone and f.collect.len == 0 and log == 2

type Keyed = object
  k, id: int
proc `<`(a, b: Keyed): bool = a.k < b.k

proc regressions() =
  let a = @[10, 20, 30, 40, 50]
  check a.iter.enumerate.skip(1).take(2).collect == @[(1, 20), (2, 30)]
  check a.iter.enumerate.stepBy(2).collect == @[(0, 10), (2, 30), (4, 50)] and a.iter.enumerate.nth(2) == some((2, 30))
  let ks = @[Keyed(k: 1, id: 0), Keyed(k: 0, id: 1), Keyed(k: 1, id: 2), Keyed(k: 0, id: 3)]
  check ks.iter.min.get.id == 1 and ks.iter.max.get.id == 2
  check ks.iter.map(x => x).min.get.id == 1 and ks.iter.map(x => x).max.get.id == 2
  check a.iter.map(x => @["a long enough string " & $x]).flatten.max.get.endsWith("50")
  check a.iter.map(x => @["a long enough string " & $x]).flatten.min.get.endsWith("10")
  check a.iter.map(x => @["a long enough string " & $x]).flatten.last.get.endsWith("50")
  check a.iter.flatMap(x => @["a long enough string " & $x, "b"]).maxByKey(s => s.len).get.endsWith("50")
  var t = a.iter.takeWhile(x => x != 20)
  check t.next == some(10) and t.next.isNone and t.next.isNone and t.collect.len == 0
  check a.iter.takeWhile(x => x != 20).chain(@[1]).collect == @[10, 1]
  for n in 0 .. 9:
    for w in 1 .. 4:
      for pulled in 0 .. 3:
        var s = (0 ..< n).iter.stepBy(w)
        var whole: seq[int]
        for x in countup(0, n - 1, w): whole.add x
        for _ in 0 ..< pulled: discard s.next
        let left = whole[min(pulled, whole.len) .. ^1]
        check s.collect == left and s.rev.collect == left.reversed
  var small = [1, 2, 3].iter
  check small.next == some(1) and small.collect == @[2, 3] and small.sum == 5 and small.rev.collect == @[3, 2]

proc rejected() =
  let a = @[1, 2]
  check not compiles(a.iter.takeWhile(x => x > 0).rev)
  check not compiles(countFrom(0).rev)
  check not compiles(a.iter.flatMap(x => a.iter).rev)
  check not compiles(a.iter.filter(x => x > 0).enumerate.rev)
  check not compiles(a.iter.map(x => x).next)
  check not compiles(a.iter.chain(@["a"]).count)

sources()
slices()
jumps()
adapters()
terminals()
laziness()
partial()
custom()
longRanges()
ends()
regressions()
rejected()
echo "ok"
