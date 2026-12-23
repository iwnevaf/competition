import direct_call, std/[monotimes, times, os, strutils]
template bench(name: string, body: untyped) =
  var best = high(int64); var r = 0
  for _ in 0..<3:
    let t = getMonoTime()
    r = body
    best = min(best, (getMonoTime() - t).inMilliseconds)
  echo name, "\t", best, "ms\t", r
proc main =
  let k = parseInt(paramStr(1))
  let n = 100_000_000
  var a = newSeq[int](1_000_000)
  for i in 0..<a.len: a[i] = i xor k
  bench "range.map.filter loop":
    var s = 0
    for i in 0..<n:
      let y = i xor k
      if y mod 3 == 0: s += y
    s
  bench "range.map.filter lazy": (0..<n).iter.map(x => x xor k).filter(x => x mod 3 == 0).sum
  bench "seq.map x100 loop":
    var s = 0
    for t in 0..<100:
      for x in a: s += x xor t
    s
  bench "seq.map x100 lazy":
    var s = 0
    for t in 0..<100: s += a.iter.map(x => x xor t).sum
    s
  bench "short(3) x1e7 loop":
    var s = 0
    for i in 0..<10_000_000:
      for j in 0..<3: s += i xor j
    s
  bench "short(3) x1e7 lazy":
    var s = 0
    for i in 0..<10_000_000: s += (0..<3).iter.map(j => i xor j).sum
    s
  bench "flatMap 1e7x5 loop":
    var s = 0
    for i in 0..<10_000_000:
      for j in 0..<5: s += i xor j
    s
  bench "flatMap 1e7x5 lazy": (0..<10_000_000).iter.flatMap(i => (0..<5).iter.map(j => i xor j)).sum
main()

proc v(a: var seq[int]) =
  echo (0..<a.len).iter.map(i => a[i] * 2).sum
  var cnt = 0
  echo (0..<a.len).iter.map(i => (inc cnt; a[i] += 1; a[i])).sum, " ", cnt
  let p = @[(1, 2), (3, 4)]
  echo p.iter.map((x, y) => x * y).sum
  let ss = @["ab", "c"]
  echo (0..<2).iter.map(i => ss[i].len).sum
var g = @[1, 2, 3]
v(g)
let kk = 10
echo (0..<3).iter.map(i => g[i] * kk).sum
