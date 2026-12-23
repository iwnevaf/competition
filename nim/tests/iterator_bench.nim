import competition
import std/[algorithm, monotimes, os, strutils, times]

var slow: seq[string]

proc elapsed(start: MonoTime): float = float((getMonoTime() - start).inMicroseconds) / 1000

proc show(x: float; digits: int): string = formatFloat(x, ffDecimal, digits).align(9)

template compare(name: string; limit: float; manual, lazy: untyped) =
  block:
    var ratios, base, own: seq[float]
    for _ in 0 ..< 7:
      var t = getMonoTime()
      let x = block: manual
      base.add elapsed(t)
      t = getMonoTime()
      let y = block: lazy
      own.add elapsed(t)
      doAssert x == y
      ratios.add own[^1] / base[^1]
    for s in [addr ratios, addr base, addr own]: sort s[]
    echo name.alignLeft(24), base[3].show(1), own[3].show(1), ratios[3].show(2)
    if limit > 0 and ratios[3] > limit: slow.add name

proc benchRangeMapFilter(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "range.map.filter", 1.5:
    var s = 0
    for i in 0 ..< n:
      let y = i xor k
      if y mod 3 == 0: s += y
    s
  do: (0 ..< n).iter.map(x => x xor k).filter(x => x mod 3 == 0).sum

proc benchSeqMap(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "seq.map", 1.5:
    var s = 0
    for t in 0 ..< 60:
      for x in a: s += x xor t
    s
  do:
    var s = 0
    for t in 0 ..< 60: s += a.iter.map(x => x xor t).sum
    s

proc benchShort(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "short", 1.5:
    var s = 0
    for i in 0 ..< n:
      for j in 0 ..< 3: s += i xor j
    s
  do:
    var s = 0
    for i in 0 ..< n: s += (0 ..< 3).iter.map(j => i xor j).sum
    s

proc benchFlatmap(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "flatMap", 1.5:
    var s = 0
    for i in 0 ..< n:
      for j in 0 ..< 5: s += i xor j
    s
  do: (0 ..< n).iter.flatMap(i => (0 ..< 5).iter.map(j => i xor j)).sum

proc benchZip(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "zip", 0:
    var s = 0
    for t in 0 ..< 60:
      for i in 0 ..< a.len: s += a[i] xor (b[i] + t)
    s
  do:
    var s = 0
    for t in 0 ..< 60: s += a.iter.zip(b).map((x, y) => x xor (y + t)).sum
    s

proc benchRev(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "rev", 0:
    var s = 0
    for t in 0 ..< 60:
      for i in countdown(a.high, 0): s = (s * 3 + a[i]) and 0xffffff
    s
  do:
    var s = 0
    for t in 0 ..< 60: s = a.iter.rev.fold(s, (s, x) => (s * 3 + x) and 0xffffff)
    s

proc benchEnumerate(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "enumerate", 0:
    var s = 0
    for t in 0 ..< 60:
      for i in 0 ..< a.len: s += a[i] xor (i + t)
    s
  do:
    var s = 0
    for t in 0 ..< 60: s += a.iter.enumerate.map((i, x) => x xor (i + t)).sum
    s

proc benchPeekable(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "peekable", 0:
    var s = 0
    for t in 0 ..< 60:
      var i = 0
      while i < a.len:
        var j = i
        while j < a.len and a[j] shr 4 == a[i] shr 4: inc j
        s += j - i + t
        i = j
    s
  do:
    var s = 0
    for t in 0 ..< 60:
      var p = a.iter.peekable
      while true:
        let x = p.next
        if x.isNone: break
        var c = 1
        while p.nextIf(y => y shr 4 == x.get shr 4).isSome: inc c
        s += c + t
    s

proc benchTakeSkipStepby(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "take.skip.stepBy", 0:
    var s = 0
    for t in 0 ..< 60:
      for i in countup(t, a.high, 2): s += a[i]
    s
  do:
    var s = 0
    for t in 0 ..< 60: s += a.iter.skip(t).stepBy(2).sum
    s

proc benchChain(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "chain", 0:
    var s = 0
    for t in 0 ..< 30:
      for x in a: s += x xor t
      for x in b: s += x xor t
    s
  do:
    var s = 0
    for t in 0 ..< 30: s += a.iter.chain(b).map(x => x xor t).sum
    s

proc benchFold(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "fold", 0:
    var s = 0
    for i in 0 ..< n: s = (s * 31 + i) and 0xffffff
    s
  do: (0 ..< n).iter.fold(0, (s, i) => (s * 31 + i) and 0xffffff)

proc benchMax(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "max", 0:
    var s = 0
    for t in 0 ..< 60:
      var m = low(int)
      for x in b: m = max(m, x xor t)
      s += m
    s
  do:
    var s = 0
    for t in 0 ..< 60: s += b.iter.map(x => x xor t).max.get
    s

proc benchAny(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "any", 0:
    var s = 0
    for t in 0 ..< 60:
      for x in a:
        if x == -t - 1:
          inc s
          break
    s
  do:
    var s = 0
    for t in 0 ..< 60: s += ord(a.iter.any(x => x == -t - 1))
    s

proc benchCollect(k, n: int; a, b: seq[int]) {.noinline.} =
  compare "collect", 0:
    var s = 0
    for t in 0 ..< 20:
      var c = newSeqOfCap[int](a.len)
      for x in a: c.add x xor t
      s += c[t]
    s
  do:
    var s = 0
    for t in 0 ..< 20: s += a.iter.map(x => x xor t).collect[t]
    s

proc main() =
  let k = 3 + paramCount()
  let n = 30_000_000
  var a, b = newSeq[int](1_000_000)
  for i in 0 ..< a.len: (a[i], b[i]) = (i xor k, i * k)
  echo "名前".alignLeft(26), "手書き".align(12), "遅延".align(11), "比".align(10)
  benchRangeMapFilter(k, n, a, b)
  benchSeqMap(k, n, a, b)
  benchShort(k, n, a, b)
  benchFlatmap(k, n, a, b)
  benchZip(k, n, a, b)
  benchRev(k, n, a, b)
  benchEnumerate(k, n, a, b)
  benchPeekable(k, n, a, b)
  benchTakeSkipStepby(k, n, a, b)
  benchChain(k, n, a, b)
  benchFold(k, n, a, b)
  benchMax(k, n, a, b)
  benchAny(k, n, a, b)
  benchCollect(k, n, a, b)
  if slow.len > 0: quit("手書きのループの 1.5 倍を超えた: " & slow.join(", "))
  echo "ok"

main()
