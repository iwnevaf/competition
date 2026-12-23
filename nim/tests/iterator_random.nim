import competition
import iterator_model
import std/random

var calls: seq[int]

template stage(r: var Rand; it0, model0, body: untyped; it, model: untyped) =
  let k = r.rand(5)
  case r.rand(9)
  of 0:
    let it = it0.map(x => x * 2 + k)
    var model: seq[int]
    for x in model0: model.add x * 2 + k
    body
  of 1:
    let it = it0.filter(x => x mod 3 != k)
    var model: seq[int]
    for x in model0: (if x mod 3 != k: model.add x)
    body
  of 2:
    let it = it0.chain(k ..< 5)
    var model: seq[int]
    for x in model0: model.add x
    for x in k ..< 5: model.add x
    body
  of 3:
    let it = it0.take(k)
    let model = model0[0 ..< min(k, model0.len)]
    body
  of 4:
    let it = it0.skip(k)
    let model = model0[min(k, model0.len) .. ^1]
    body
  of 5:
    let it = it0.stepBy(k + 1)
    var model: seq[int]
    for i in 0 ..< model0.len: (if i mod (k + 1) == 0: model.add model0[i])
    body
  of 6:
    let it = it0.enumerate.map((i, x) => i * k + x)
    var model: seq[int]
    for i, x in model0: model.add i * k + x
    body
  of 7:
    let it = it0.zip(k .. 9).map((x, y) => x * 10 + y)
    var model: seq[int]
    for i, x in model0: (if k + i <= 9: model.add x * 10 + k + i)
    body
  of 8:
    let it = it0.rev
    var model: seq[int]
    for i in countdown(model0.high, 0): model.add model0[i]
    body
  else:
    calls.setLen 0
    doAssert it0.inspect(x => calls.add(x)).count == model0.len and calls == model0
    let it = it0.map(x => some(x).get).filterMap(x => (if x > k: some(x - k) else: none(int)))
    var model: seq[int]
    for x in model0: (if x > k: model.add x - k)
    body

template forward(r: var Rand; it0, model0, body: untyped; it, model: untyped) =
  let k = r.rand(5)
  case r.rand(7)
  of 0:
    let it = it0.takeWhile(x => x != k)
    var model: seq[int]
    for x in model0:
      if x == k: break
      model.add x
    body
  of 1:
    let it = it0.skipWhile(x => x != k)
    var model: seq[int]
    for x in model0: (if model.len > 0 or x == k: model.add x)
    body
  of 2:
    let it = it0.flatMap(x => (0 ..< x mod 3).iter.map(y => x * y + k))
    var model: seq[int]
    for x in model0:
      for y in 0 ..< x mod 3: model.add x * y + k
    body
  of 3:
    let it = it0.scan(k, (st, x) => (st += x; if st > 40: none(int) else: some(st)))
    var model: seq[int]
    var st = k
    for x in model0:
      st += x
      if st > 40: break
      model.add st
    body
  of 4:
    let it = it0.peekable
    let model = model0
    body
  of 6:
    let it = it0.mapWhile(x => (if x == k: none(int) else: some(x * 3 - k)))
    var model: seq[int]
    for x in model0:
      if x == k: break
      model.add x * 3 - k
    body
  of 5:
    let it = it0.cycle.take(k * 3)
    var model: seq[int]
    if model0.len > 0:
      for i in 0 ..< k * 3: model.add model0[i mod model0.len]
    body
  else:
    let it = it0.map(x => @[x, k]).flatMap(p => (let q = @[p[0], p.len]; p.iter.zip(0 .. 1).map((x, i) => x + q[i])))
    var model: seq[int]
    for x in model0: model.add [x + x, k + 2]
    body

proc chains(r: var Rand) =
  let a = r.seqOf(8, 9)
  stage(r, a.iter, a, (block:
    forward(r, i1, m1, agree(i2, m2), i2, m2)), i1, m1)

proc afterForward(r: var Rand) =
  let a = r.seqOf(8, 9)
  forward(r, a.iter, a, agree(i1.filter(x => x mod 4 > 0).enumerate, (block:
    var want: seq[(int, int)]
    for x in m1: (if x mod 4 > 0: want.add (want.len, x))
    want)), i1, m1)

runRandom:
  chains(r)
  afterForward(r)
