import competition
import std/tables
type C = object
  id: int
  p: ref int
var copies: int
proc `=copy`(a: var C, b: C) =
  if a.p != b.p: inc copies
  a.id = b.id
  a.p = b.p
proc `=dup`(b: C): C = 
  inc copies
  result.id = b.id
  result.p = b.p
proc mk(i: int): C = (result.id = i; new result.p)
proc `<`(a, b: C): bool = a.id < b.id

template cnt(expected: int; body: untyped) =
  copies = 0
  body
  doAssert copies == expected, astToStr(body) & ": " & $copies
proc main =
  var a: seq[C]
  for i in 0..<10: a.add mk(i)
  var g: seq[seq[C]]
  for i in 0..<4: g.add @[mk(i), mk(i)]
  var s = 0
  cnt 0: s += a.iter.map(x => x.id).sum
  cnt 0: s += a.iter.filter(x => x.id > 3).map(x => x.id).sum
  cnt 0: s += a.iter.enumerate.filter((i, x) => i > 1).map((i, x) => x.id + i).sum
  cnt 0: s += a.iter.zip(a).map((x, y) => x.id + y.id).sum
  cnt 0: s += g.iter.zip(g.iter.skip(1)).filter((x, y) => x.len > 0).enumerate.map((i, (x, y)) => x.len + y[0].id).sum
  cnt 0: s += a.iter.zip(a).zip(a.iter.zip(a)).count
  cnt 0: s += a.iter.rev.enumerate.map((i, x) => x.id).sum
  cnt 0: s += a.iter.chain(a).skip(1).stepBy(2).take(5).takeWhile(x => x.id < 100).map(x => x.id).sum
  cnt 0: (for x in a.iter: s += x.id)
  cnt 0: (for x in a.iter.filter(x => x.id > 2): s += x.id)
  cnt 10: (for (i, x) in a.iter.enumerate: s += x.id)
  cnt 10: (for t in a.iter.enumerate: s += t[1].id)
  cnt 0: s += g.iter.flatMap(r => r.iter).map(x => x.id).sum
  cnt 0: s += g.iter.flatten.map(x => x.id).sum
  cnt 0: s += g.iter.enumerate.flatMap((i, r) => r.iter.map(x => x.id * r.len + i)).sum
  cnt 0: s += a.windows(3).map(w => w[0].id).sum
  cnt 0: (var p = a.iter.peekable; while p.nextIf(x => x.id < 0).isSome: discard; s += p.map(x => x.id).sum)
  cnt 0: s += ord(a.iter.any(x => x.id > 5)) + ord(a.iter.all(x => x.id > 5)) + a.iter.position(x => x.id == 5).get
  cnt 1: s += a.iter.find(x => x.id == 5).get.id
  cnt 0: (let it = @[mk(1), mk(2)].iter; let i2 = it; let i3 = i2.map(x => x.id); s += i3.sum)
  cnt 0: s += (0..<10).iter.map(i => mk(i)).filter(x => x.id > 2).collect.len
  cnt 0: s += (0..<10).iter.map(i => mk(i)).enumerate.zip(0..99).chain((0..<10).iter.map(i => ((i, mk(i)), i))).collect.len
  cnt 0: s += (0..<10).iter.map(i => mk(i)).peekable.collect.len
  cnt 0: s += (0..<10).iter.map(i => mk(i)).maxByKey(x => x.id).get.id
  cnt 0: s += (0..<10).iter.map(i => (mk(i), i)).unzip[0].len
  cnt 0: s += (0..<10).iter.fold(newSeq[C](), (acc, x) => (var b = acc; b.add mk(x); b)).len
  cnt 1: s += {1: mk(3)}.toTable.iter.map((k, v) => v.id).sum
  cnt 10: s += a.iter.collect.len
  cnt 0: (let c = mk(9); s += a.iter.map(x => x.id + c.id + a[0].id).sum)
  cnt 1: s += a.iter.last.get.id
  cnt 1: s += a.iter.max.get.id + 1
  cnt 1: s += a.iter.min.get.id + 1
  cnt 1: s += a.iter.maxBy((x, y) => cmp(x.id, y.id)).get.id
  cnt 1: s += a.iter.filter(x => x.id > 2).enumerate.maxByKey((i, x) => x.id).get[1].id
  cnt 1: s += a.iter.chain(a).last.get.id
  cnt 1: s += g.iter.flatten.first.get.id + 1
  cnt 0: s += (0..<10).iter.map(i => mk(i)).max.get.id
  doAssert s > 0
main()
echo "ok"
