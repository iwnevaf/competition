import direct_call, std/random
# 入れ子・捕捉の種類を変えて手書きループと比べる
type P = object
  s: seq[int]
  k: int
proc one(rng: var Rand) =
  let n = rng.rand(0..6)
  var g = newSeq[seq[int]](n)
  for v in g.mitems:
    for _ in 0..<rng.rand(0..5): v.add rng.rand(0..9)
  let p = P(s: @[rng.rand(5), 2], k: rng.rand(9))
  let name = "ab"
  var cnt = 0
  let a = g.iter.flatMap(r => r.iter.flatMap(x => (0..<x).iter.map(y => (inc cnt; x * y + r.len + p.s[0] + name.len)))).sum
  var b, c2 = 0
  for r in g:
    for x in r:
      for y in 0..<x: (inc c2; b += x * y + r.len + p.s[0] + name.len)
  doAssert a == b and cnt == c2
  let a2 = g.iter.flatMap(r => (let q = r.len * 2; let t = P(s: r, k: q); r.iter.map(x => x * q + t.k))).sum
  var b2 = 0
  for r in g:
    for x in r: b2 += x * (r.len * 2) + r.len * 2
  doAssert a2 == b2
var rng = initRand(1)
for _ in 0..<20000: one(rng)
echo "ok"
