import direct_call, chain_module
import std/algorithm

template check(cond: bool) = doAssert cond

block returned:
  proc multiples(k: int): auto = (0 ..< 4).iter.map(x => x * k)
  proc overArg(a: seq[int], k: int): auto = a.iter.map(x => x + k)
  let a = @[1, 2, 3]
  let (p, q, r) = (multiples(3), multiples(4), a.overArg(10))
  check (p.sum, q.sum, r.sum) == (18, 24, 36)

block ownedInLambda:
  let s = (0 ..< 4).iter.flatMap(i => (let t = @[i, i + 1, i + 2]; (0 ..< 3).iter.map(j => t[j]))).sum
  var naive = 0
  for i in 0 ..< 4:
    for j in 0 ..< 3: naive += i + j
  check s == naive

block largeElement:
  type Big = tuple[a, b, c, d: int]
  let v = @[(1, (1, 2, 3, 4).Big), (2, (5, 6, 7, 8).Big)]
  check v.iter.map(b => (b[0], b[1])).flatMap((i, b) => (0 ..< 3).iter.map(x => x * b[3] + i)).sum == 45

block refCapture:
  type R = ref object
    v: int
  proc mk(k: int): auto =
    let r = R(v: k)
    (0 ..< 3).iter.map(x => x + r.v)
  let (a, b) = (mk(3), mk(4))
  check (a.sum, b.sum) == (12, 15)

block closures:
  proc run(k: int) =
    let f = proc(x: int): int = x + k
    check (0 ..< 3).iter.map(x => f(x)).sum == 9
    check (0 ..< 3).iter.map(f).sum == 9
    var g = proc(x: int): int = x * k
    check (0 ..< 3).iter.map(g).sum == 6
  run(2)

block localRecursion:
  proc run() =
    let g = @[@[1, 2], @[3], @[], @[]]
    proc size(v: int): int = 1 + g[v].iter.map(u => size(u)).sum
    check size(0) == 4
  run()

block closureInBody:
  proc run(b: var seq[int]) =
    let k = 1
    check (0 ..< 3).iter.map(i => (var a = @[3, i, 1]; a.sort(proc(p, q: int): int = cmp(q * k, p * k)); a[0])).sum == 9
    check (0 ..< b.len).iter.map(i => (b[i] += 1; b[i])).sum == 9
  var b = @[1, 2, 3]
  run(b)

block otherModule:
  check chain(@[1, 2], 3).sum == 9
  check chain(@[1'i32, 2], 3'i32).map(x => x.int).sum == 9
  check chain(@[1, 2], 5).map(x => x + 1).sum == 17

echo "ok"
