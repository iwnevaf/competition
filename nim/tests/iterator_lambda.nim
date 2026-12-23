import competition
import iterator_module_a
import iterator_module_b
import std/[algorithm, deques, math, options, sequtils, sets, strformat, strutils, sugar, tables]

template check(cond: untyped) = doAssert cond, astToStr(cond)

type
  Big = object
    a, b, c, d: int
  Node = ref object
    v: int

var global = 5
let globalSeq = @[1, 2, 3]

proc double(x: int): int = x * 2
proc plus(x, y: int): int = x + y

proc patterns() =
  let a = @[1, 2, 3]
  let pairs = @[(1, (2, 3)), (4, (5, 6))]
  check a.iter.map(x => x + 1).collect == @[2, 3, 4]
  check a.iter.map((x) => x + 1).sum == 9
  check a.iter.map(proc(x: int): int = x + 1).sum == 9
  check a.iter.map(_ => 1).sum == 3
  check pairs.iter.map((i, (a, b)) => i + a + b).collect == @[6, 15]
  check pairs.iter.map((_, x) => x[1]).collect == @[3, 6]
  check pairs.iter.map((_, (_, b)) => b).collect == @[3, 6]
  check a.iter.fold(0, (acc, x) => acc + x) == 6
  check pairs.iter.fold(0, (acc, (i, (_, b))) => acc + i * b) == 27
  check a.iter.map(x => (let y = x + 1; y * y)).sum == 29
  check a.iter.map(x => (if x > 1: x else: 0)).sum == 5
  check a.iter.map(x => (case x
    of 1: 10
    else: 0)).sum == 10
  check a.iter.map(x => (var s = 0; for i in 0 .. x: s += i; s)).sum == 10
  check a.iter.map(x => (var s = 0; (for i in 0 .. x: (if i != 2: s += i)); s)).sum == 6
  check a.iter.map(double).sum == 12 and a.iter.fold(0, plus) == 6 and a.iter.fold(0, max) == 3
  check a.iter.map(x => (if x == 2: return 20; x)).collect == @[1, 20, 3]
  check a.iter.map(x => (if x == 2: return 20 else: return x)).collect == @[1, 20, 3]
  check a.iter.map(x => x.float / 2).sum == 3.0
  check a.iter.map(x => (try: parseInt("z") except ValueError as e: e.msg.len + x)).count == 3
  check a.iter.map(x => x mod 2 == 0).collect == @[false, true, false]
  check a.iter.map(x => fmt"{x}-{a.len}").collect(string) == "1-32-33-3"
  check a.iter.map(x => &"{x:>3}").collect(string) == "  1  2  3"

proc borrowed() =
  let a = @[3, 1, 2, 5]
  let k = 2
  let words = @["ab", "c", "", "def"]
  check a.iter.map(x => some(x * k).get).collect == @[6, 2, 4, 10]
  check a.iter.map(x => a.iter.max.get).sum == 20
  check a.iter.map(x => a.iter.find(y => y >= x).get).collect == @[3, 3, 3, 5]
  check a.windows(2).map(w => w.max.get).collect == @[3, 2, 5]
  check a.iter.enumerate.map((i, x) => some(x * i).get).collect == @[0, 1, 4, 15]
  check a.iter.map(x => (let y = x * k; some(y).get)).collect == @[6, 2, 4, 10]
  check a.iter.map(x => (block: some(x * k).get)).collect == @[6, 2, 4, 10]
  check a.iter.map(x => (if x == 1: return 0; some(x * k).get)).collect == @[6, 0, 4, 10]
  check a.iter.map(x => a.iter.map(y => y * x).collect[1]).collect == a
  check a.iter.map(x => {x: x * k}.toTable[x]).collect == @[6, 2, 4, 10]
  check words.iter.map(w => some(w & "!").get).collect == @["ab!", "c!", "!", "def!"]
  check words.iter.filter(w => some(w.len > 0).get).count == 3
  check a.iter.map(x => (let a = a[0] * x; a)).sum == 33
  check a.iter.fold(0, (acc, x) => some(acc + x).get) == 11

proc captures(n: int; b: var seq[int]; o: openArray[int]; w: var openArray[int]; big: Big): int =
  let small = 2
  let pair = (1, 2)
  let s = @[1, 2, 3]
  let str = "abc"
  let t = {1: 10}.toTable
  let hs = [1].toHashSet
  let node = Node(v: 7)
  let cl = proc(x: int): int = x + n
  let arr = [1, 2, 3, 4, 5]
  let arrSmall = [1, 2]
  let opt = some(4)
  var v = 0
  var clv = proc(x: int): int = x * n
  let r = (0 ..< 3).iter
  check r.map(i => i + n + small + pair[1] + big.d).sum == 3 + 3 * (n + 4 + big.d)
  check r.map(i => s[i] + str.len + t[1] + hs.len + node.v + arr[i] + arrSmall[0] + opt.get).sum == 6 + 9 + 30 + 3 + 21 + 6 + 3 + 12
  check r.map(i => (v += i; b[i] += 1; w[i] = i * 10; w[i] += 1; o[i] + v)).sum == 6 + 4
  check v == 3 and b == @[2, 3, 4] and w[0] == 1 and w[2] == 21
  check r.map(i => w[i]).sum == 33 and r.map(i => o.len + w.len).sum == 18
  check r.map(cl).sum == 3 + 3 * n and r.map(clv).sum == 3 * n and r.map(x => clv(cl(x))).sum == (3 + 3 * n) * n
  check r.map(i => (node.v += i; node.v)).last == some(10)
  check r.flatMap(i => arrSmall.iter.map(x => x * i)).sum == 9
  check r.flatMap(i => arr.iter.map(x => x * i)).sum == 45
  check r.flatMap(i => opt.iter).sum == 12
  check r.flatMap(i => t.iter).map((k, x) => k + x).sum == 33
  check r.map(i => global + globalSeq[i]).sum == 21
  for f in 0 ..< 2:
    check r.map(i => i * f).sum == 3 * f
  for q in @[@[1], @[2, 3]]:
    check r.map(i => i + q.len).sum == 3 + 3 * q.len
  try: raise newException(ValueError, "four")
  except ValueError as e: check r.map(i => e.msg.len).sum == 12
  proc size(d: int): int = 1 + (0 ..< d).iter.map(u => size(u)).sum
  check size(4) == 16
  proc helper(x: int): int = x + v
  check r.map(helper).sum == 12 and r.map(x => helper(x)).sum == 12
  result = 1
  r.forEach(i => (result += i))
  check r.map(i => result).sum == 12
  let old = result
  check r.flatMap(i => r.map(j => old * j)).sum == 36

proc closures() =
  let k = 2
  let a = @[1, 2, 3]
  check a.iter.map(x => (var s = @[3, x, 1]; s.sort(proc(p, q: int): int = cmp(q * k, p * k)); s[0])).sum == 9
  check a.iter.map(x => a.sortedByIt(-it * x)[0]).sum == 9
  check a.iter.map(x => a.mapIt(it * x).foldl(a + b)).sum == 36
  proc run(b: var seq[int]) =
    check a.iter.map(x => (b[0] += x; b.sorted(proc(p, q: int): int = cmp(p * k, q * k))[0])).count == 3
  var b = @[0, 9]
  run(b)
  check b == @[6, 9]
  check a.iter.map(x => (let inner = proc(y: int): int = y + x + k; inner(1))).sum == 15
  let fs = a.iter.map(x => (proc(y: int): int = x * y)).collect
  check fs[0](10) + fs[2](10) == 40
  template bump(v: untyped): untyped = v + k
  check a.iter.map(x => bump(x)).sum == 12
  template viaTemplate(n: int): untyped =
    let hidden = n * 2
    a.iter.map(x => x + hidden).sum
  let hidden = 100
  check viaTemplate(1) == 12 and a.iter.map(x => viaTemplate(x) + hidden).sum == 354

proc nesting() =
  let g = @[@[1, 2], @[3], @[]]
  let k = 10
  check (0 ..< 3).iter.flatMap(v => g[v].iter.map(u => (v, u))).map((v, u) => v * k + u).sum == 16
  check g.iter.flatMap(r => r.iter.flatMap(x => (0 ..< x).iter.map(y => x * y + r.len + k))).sum == 80
  check g.iter.map(r => r.iter.map(x => r.iter.map(y => x * y + k).sum).sum).sum == 9 + 40 + 19
  check g.iter.enumerate.flatMap((i, r) => r.iter.enumerate.map((j, x) => (i, j, x))).collect ==
    @[(0, 0, 1), (0, 1, 2), (1, 0, 3)]
  var total = 0
  g.iter.forEach(r => (r.iter.forEach(x => (total += x * k))))
  check total == 60
  check (0 ..< 3).iter.flatMap(i => (let t = @[i, i + 1]; (0 ..< 2).iter.flatMap(j => (0 ..< 2).iter.map(l => t[j] * l)))).sum == 9

proc modules() =
  let (a, b, c) = (@[1, 2], @[1'i32, 2], @[0.5])
  check chained(a, 3).sum == 9 and chained(b, 3'i32).map(x => x.int).sum == 9
  check chained(c, 2.0).collect == @[1.0]
  check twice(@[1, 2], 3) == @[6, 9, 6, 7] and twice(@[1'i8], 2'i8) == @[4'i8, 4]
  check named(1, @[1, 2]) == 8
  proc generic[T](a: seq[T]; k: T): int = a.iter.map(x => x * k).map(x => int(x) + a.len).sum
  check generic(@[1, 2], 3) == 13 and generic(@[1'i32, 2], 3'i32) == 13 and generic(@[1, 2], 4) == 16

proc parameters() =
  proc sunk(s: sink seq[int]; b: sink Big): int = (0 ..< 2).iter.map(x => x + s[0] + b.d).sum
  proc converted(T: typedesc; a: seq[int]): seq[T] = a.iter.map(x => T(x) + default(T)).collect
  proc sized[N: static int](a: array[N, int]): int = a.iter.map(x => x * N).sum
  proc text(v: var int): string = (0 ..< 2).iter.map(x => fmt"{x + v}").collect(string)
  proc counter(): proc(): int =
    var c = 0
    let a = @[1, 2]
    result = proc(): int =
      inc c
      a.iter.map(x => x * c).sum
  iterator shifted(a: seq[int]): int =
    for x in a.iter.map(x => x + a.len): yield x
  iterator lazily(a: seq[int]): int {.closure.} =
    let k = 2
    for x in a.iter.map(x => x + k): yield x
  proc total[X](values: X): int = values.iter.map(x => x * 2).sum
  check sunk(@[3], Big(d: 4)) == 15
  check converted(float, @[1, 2]) == @[1.0, 2.0]
  check sized([1, 2, 3, 4, 5]) == 75
  var v = 3
  check text(v) == "34"
  let c = counter()
  check c() == 3 and c() == 6
  let a = @[1, 2]
  var walked: seq[int]
  for x in shifted(a): walked.add x
  for x in lazily(a): walked.add x
  check walked == @[3, 4, 3, 4]
  var calls = 0
  check total((0 ..< 3).iter.map(x => (inc calls; x))) == 6 and calls == 3
  check total(@[1, 2]) == 6 and total(0 ..< 3) == 6 and total([1, 2, 3, 4]) == 20 and total(a) == 6
  var rows = @[@[1, 2], @[3]]
  for row in rows.mitems:
    for x in row.iter.map(x => x + 1).collect: row.add x
  check rows == @[@[1, 2, 2, 3], @[3, 4]]

proc lifetimes() =
  proc multiples(k: int): auto = (0 ..< 4).iter.map(x => x * k)
  proc pairShift(p: (int, int)): auto = (0 ..< 3).iter.map(x => x * p[0] + p[1])
  proc overArg(a: seq[int]; k: int): auto = a.iter.map(x => x + k + a.len)
  proc owned(n: int): auto = newSeqWith(n, n).iter.map(x => x + n)
  proc ofString(s: string): auto = s.iter.map(c => ord(c) - ord('0') + s.len)
  proc ofTemporaries(n: int): auto =
    ($n).iter.map(c => ord(c) - ord('0')).chain({1: n}.toTable.iter.map((k, v) => v))
      .chain([n, n].toHashSet.iter).chain([n, n, n, n].iter).chain(some((n, 0, 0, 0)).iter.map(t => t[0]))
      .chain([n].toDeque.iter)
  check ofString("12").sum == 7
  check ofTemporaries(5).sum == 45
  proc ofRef(k: int): auto =
    let r = Node(v: k)
    (0 ..< 3).iter.map(x => x + r.v)
  proc ofClosure(k: int): auto =
    let f = proc(x: int): int = x * k
    (0 ..< 3).iter.map(x => f(x))
  proc ofArray(k: int): auto =
    let pair = [1, 2]
    (0 ..< 3).iter.flatMap(x => pair.iter.map(y => x * y + k))
  let a = @[1, 2, 3]
  check ofArray(3).sum == 27
  let its = (multiples(3), multiples(4), pairShift((2, 1)), overArg(a, 1), owned(3), ofRef(5), ofClosure(6))
  check (its[0].sum, its[1].sum, its[2].sum, its[3].sum, its[4].sum, its[5].sum, its[6].sum) ==
    (18, 24, 9, 18, 18, 18, 18)
  template bothWays(make: untyped; expected: int) =
    block:
      let made = make
      check made.sum == expected
      var it = made
      var moved = @[made, made]
      var s = 0
      while true:
        let x = it.next
        if x.isNone: break
        s += x.get
        let saved = it
        it = saved
        moved.add it
      check s == expected
      check moved[0].sum == expected
      check moved[^1].sum == 0
  let bigs = @[(1, Big(a: 1, d: 4)), (2, Big(a: 5, d: 8))]
  bothWays bigs.iter.flatMap((i, b) => (0 ..< 3).iter.map(x => x * b.d + i)), 45
  bothWays bigs.iter.map(b => (b[0], b[1])).flatMap((i, b) => (0 ..< 3).iter.map(x => x * b.d + i)), 45
  bothWays a.iter.map(x => @[x, x]).flatMap(r => r.iter.map(y => y * r.len)), 24
  bothWays a.iter.map(x => @[x, x]).enumerate.flatMap((i, r) => r.iter.map(y => y * r.len + i)), 30
  bothWays a.iter.flatMap(i => (let t = @[i, i + 1]; let u = Big(d: i); (0 ..< 2).iter.map(j => t[j] + u.d))), 27
  bothWays a.iter.flatMap(i => (let t = @[i]; a.iter.flatMap(j => (0 ..< 1).iter.map(l => t[l] * j)))), 36
  bothWays a.iter.flatMap(i => (let f = proc(x: int): int = x * i; (0 ..< 3).iter.map(j => f(j)))), 18
  bothWays a.iter.flatMap(i => (let n = Node(v: i); (0 ..< 3).iter.map(j => n.v * j))), 18
  bothWays a.iter.map(x => [x, x, x, x, x]).flatMap(r => r.iter.map(y => y)), 30
  bothWays a.iter.map(x => [x, x, x, x, x]).flatten, 30
  bothWays a.iter.map(x => some(@[x])).flatten.flatten, 6
  bothWays @[@[@[1, 2]], @[@[3], @[4]]].iter.flatten.flatten, 10

proc sorting() =
  var n = 0
  let base = @[3]
  let node = Node(v: 1)
  let add2 = proc(x: int): int = x + 2
  (0 .. 2).iter.forEach(x => (var a = base; a.add x; a.sort(proc(p, q: int): int = cmp(q, p)); n += a[1]))
  check n == 3
  (0 .. 2).iter.forEach(x => (var a = @[3, x]; a.sort(proc(p, q: int): int = cmp(q, p)); node.v += add2(a[1])))
  check node.v == 10
  let seen = (0 .. 2).iter.inspect(x => (var a = @[3, x]; a.sort(proc(p, q: int): int = cmp(q, p)); n += a[1])).sum
  check seen == 3 and n == 6

proc returns() =
  let s = @["a long enough string one", "a long enough string two", "a long enough string three"]
  check (0 .. 2).iter.map(x => (block L:
    if x == 1: return 10
    0)).collect == @[0, 10, 0]
  check (0 .. 2).iter.map(x => (block L:
    for i in 0 .. 5:
      if i == x + 3: return i
      if i == 4: break L
    7)).collect.len == 3
  check (0 .. 2).iter.map(x => some(if x == 0: return "zero" else: s[x] & "!").get).collect ==
    @["zero", s[1] & "!", s[2] & "!"]
  check (0 .. 2).iter.map(x => (if x == 0: return 9 else: x) + 1).collect == @[9, 2, 3]

proc overloads() =
  var a = @["a long enough string one", "b"]
  proc at(i: int): lent string = a[i]
  check (0 .. 1).iter.map(i => at(i)).collect == a
  proc add(x, y: int): int = x + y
  var st: seq[int]
  (0 .. 2).iter.forEach(x => st.add(add(x, 1)))
  check st == @[1, 2, 3]
  proc f(x: int): int = x + st.len
  proc f(x: string): int = x.len + st.len
  check (0 .. 1).iter.map(x => f(x) + f($x)).collect == @[7, 8]

proc hidden() =
  let k = 2
  let fooBar = 5
  template bump(x: int): int = x + k
  check (0 .. 1).iter.map(x => (let s = "ok k"; bump(x) + s.len)).collect == @[6, 7]
  check (0 .. 1).iter.map(x => (let t = (k: x); bump(t.k))).collect == @[2, 3]
  check (0 .. 1).iter.map(x => fmt"{foo_bar}{x}{k + 1}").collect == @["503", "513"]
  check (0 .. 1).iter.map(x => fmt"{foobar:>2}").collect == @[" 5", " 5"]

patterns()
borrowed()
hidden()
sorting()
returns()
overloads()
block:
  var b = @[1, 2, 3]
  var w = [0, 0, 0]
  check captures(3, b, [1, 2, 3], w, Big(d: 1)) == 4
closures()
nesting()
modules()
parameters()
lifetimes()
block topLevel:
  let c = 3
  for i in 0 ..< 2:
    let s = @[i, c]
    check s.iter.map(x => x + i + c).sum == i + c + 2 * (i + c)
let sugared = collect(newSeq, for x in 0 ..< 3: x * 2)
check sugared.iter.collect == @[0, 2, 4]
echo "ok"
