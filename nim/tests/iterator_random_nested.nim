import competition
import iterator_model
import std/[random, strutils]

template agreeBothEnds(r: var Rand; it: untyped; expected: untyped) =
  let want = expected
  agree(it, want)
  var backward: typeof(want)
  for i in countdown(want.high, 0): backward.add want[i]
  doAssert it.rev.collect == backward
  var c = it.rev
  for x in backward: doAssert c.next == some(x)
  doAssert c.next.isNone
  let n = r.rand(want.len + 1)
  doAssert it.rev.skip(n).collect == backward[min(n, want.len) .. ^1]
  doAssert it.rev.take(n).collect == backward[0 ..< min(n, want.len)]
  doAssert it.nth(n) == (if n < want.len: some(want[n]) else: none(typeof(want[0])))

proc sizedStage(r: var Rand) =
  let a = r.seqOf(8, 9)
  let (k, l, m) = (r.rand(5), r.rand(1 .. 4), r.rand(5))
  var want: seq[int]
  for i, x in a: want.add x * k + i
  agreeBothEnds(r, a.iter.enumerate.map((i, x) => x * k + i), want)
  agreeBothEnds(r, a.iter.take(m), a[0 ..< min(m, a.len)])
  agreeBothEnds(r, a.iter.skip(m), a[min(m, a.len) .. ^1])
  want.setLen 0
  for i in countup(m, a.high, l): want.add a[i]
  agreeBothEnds(r, a.iter.skip(m).stepBy(l), want)
  want.setLen 0
  for i, x in a: (if i < m: want.add x * 10 + i)
  agreeBothEnds(r, a.iter.zip(0 ..< m).map((x, i) => x * 10 + i), want)
  agreeBothEnds(r, a.iter.filter(x => x > k).chain(k ..< 3), (block:
    want.setLen 0
    for x in a: (if x > k: want.add x)
    for x in k ..< 3: want.add x
    want))
  var parts: seq[seq[int]]
  for i in countup(0, a.high, l): parts.add a[i ..< min(i + l, a.len)]
  agreeBothEnds(r, a.chunks(l).map(c => c.collect), parts)
  parts.setLen 0
  for i in 0 .. a.len - l: parts.add a[i ..< i + l]
  agreeBothEnds(r, a.windows(l).map(c => c.collect), parts)

proc mixedEnds(r: var Rand) =
  let a = r.seqOf(8, 9)
  let (k, l) = (r.rand(4), r.rand(1 .. 3))
  template run(it: untyped) =
    let whole = it.collect
    var c = it.rev
    var (lo, hi) = (0, whole.len)
    while true:
      let x = c.next
      if lo == hi:
        doAssert x.isNone
        break
      dec hi
      doAssert x == some(whole[hi])
      if r.rand(1) == 0:
        let rest = c.rev
        doAssert rest.collect == whole[lo ..< hi]
        doAssert rest.count == hi - lo
        var d = rest
        if lo < hi:
          doAssert d.next == some(whole[lo])
          inc lo
          c = d.rev.rev.rev
      if r.rand(3) == 0: break
  template runSame(it: untyped) =
    let whole = it.collect
    var c = it.rev.rev
    for x in whole: doAssert c.next == some(x)
    doAssert c.next.isNone
  runSame a.iter.enumerate.skip(k)
  runSame a.iter.stepBy(l).enumerate
  runSame a.iter.chain(a).zip(0 ..< 9).take(k)

proc nested(r: var Rand) =
  var g: seq[seq[int]]
  for _ in 0 ..< r.rand(5): g.add r.seqOf(4, 6)
  let p = Model(items: @[@[r.rand(5), 2]])
  let (k, name) = (r.rand(5), "ab")
  var count = 0
  var want: seq[int]
  for i, row in g:
    for x in row:
      for y in 0 ..< x: want.add x * y + row.len + p.items[0][0] + name.len + i * k
  agree(g.iter.enumerate.flatMap((i, row) => row.iter.flatMap(x => (0 ..< x).iter.map(y =>
    (inc count; x * y + row.len + p.items[0][0] + name.len + i * k)))), want)
  count = 0
  doAssert g.iter.flatMap(row => row.iter.map(x => (inc count; x))).count == count
  doAssert count == g.iter.map(row => row.len).sum
  want.setLen 0
  for row in g:
    for x in row: want.add x * row.len + row.len + k
  agree(g.iter.flatMap(row => (let q = row.len; let m = Model(items: @[row]); row.iter.map(x =>
    x * q + m.items[0].len + k))), want)
  agree(g.iter.map(row => row).flatMap(row => row.iter.map(x => x * row.len + row.len + k)), want)
  want.setLen 0
  for row in g:
    for x in row:
      for j in 0 ..< 3: want.add (x + j) * k
  agree(g.iter.flatten.map(bigOf).flatMap(b => (0 ..< 3).iter.map(j => [b.a, b.b, b.c][j] * k)), want)
  agree(g.iter.flatMap(row => row.iter.map(x => (x, bigOf(x)))).flatMap((x, b) =>
    (0 ..< 3).iter.map(j => (b.e - 4 + j) * k)), want)
  var words: seq[string]
  for i, row in g: words.add $i & row.join(",")
  agree(g.iter.enumerate.map((i, row) => $i & row.iter.map(x => $x).collect.join(",")), words)
  var pairs: seq[(seq[int], string)]
  for i in 0 ..< min(g.len, words.len) - 1: pairs.add (g[i], words[i + 1])
  agree(g.iter.zip(words.iter.skip(1)), pairs)
  agree(g.iter.zip(words.iter.map(w => w & "").skip(1)), pairs)

proc extremes(r: var Rand) =
  let a = r.seqOf(8, 9)
  var tagged: seq[(int, int)]
  for i, x in a: tagged.add (x div 3, i)
  var (lo, hi) = (none((int, int)), none((int, int)))
  for t in tagged:
    if lo.isNone or t[0] < lo.get[0]: lo = some(t)
    if hi.isNone or t[0] >= hi.get[0]: hi = some(t)
  doAssert tagged.iter.minByKey(t => t[0]) == lo and tagged.iter.maxByKey(t => t[0]) == hi
  doAssert tagged.iter.minBy((s, t) => cmp(s[0], t[0])) == lo
  doAssert tagged.iter.maxBy((s, t) => cmp(s[0], t[0])) == hi
  let text = if lo.isSome: some((lo.get[0], $lo.get[1])) else: none((int, string))
  doAssert tagged.iter.map(t => (t[0], $t[1])).minByKey(t => t[0]) == text

runRandom:
  sizedStage(r)
  mixedEnds(r)
  nested(r)
  extremes(r)
