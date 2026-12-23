import competition
import std/[deques, monotimes, random, sequtils, sets, times]
import std/math

{.warning[UnsafeSetLen]: off, warning[UnsafeDefault]: off.}

proc bruteGcd(a, b: int): int =
  for d in countdown(max(abs(a), abs(b)), 1):
    if a mod d == 0 and b mod d == 0: return d

proc bruteLcm(a, b: int): int =
  if a == 0 or b == 0: return 0
  for k in 1 .. abs(b):
    if k * abs(a) mod b == 0: return k * abs(a)

template raises(E: typedesc; body: untyped): bool =
  block:
    var raised = false
    try: discard body
    except E: raised = true
    raised

proc bytes[T]() =
  ## 8 ビット整数の全組み合わせ。
  for a in int(low(T)) .. int(high(T)):
    for b in int(low(T)) .. int(high(T)):
      let (x, y) = (T(a), T(b))
      if T is uint8 or a != int(low(T)) and b != int(low(T)):
        doAssert int(gcd(x, y)) == bruteGcd(a, b), $(a, b)
        let expected = bruteLcm(a, b)
        if expected <= int(high(T)): doAssert int(lcm(x, y)) == expected, $(a, b)
        elif T is int8: doAssert raises(OverflowDefect, lcm(x, y)), $(a, b)
      if b != 0 and not (T is int8 and a == -128 and b == -1):
        let (p, q) = if b < 0: (-a, -b) else: (a, b)
        doAssert int(floorDiv(x, y)) == p.euclDiv(q), $(a, b)
        doAssert int(ceilDiv(x, y)) == -euclDiv(-p, q), $(a, b)

proc nearMaximum[T]() =
  let m = high(T)
  doAssert gcd(m, m - 1) == 1 and gcd(m, m) == m and gcd(m, T(0)) == m and gcd(T(0), m) == m
  doAssert lcm(m, m) == m and lcm(m, T(1)) == m and lcm(T(0), T(0)) == 0 and lcm(m, T(0)) == 0
  doAssert ceilDiv(m, T(2)) == m div 2 + 1 and ceilDiv(m, m) == 1 and ceilDiv(T(1), m) == 1
  doAssert ceilDiv(m, T(1)) == m and floorDiv(m, T(1)) == m and ceilDiv(T(0), m) == 0
  doAssert gcd(m, 1) == 1 and lcm(m, 1) == m and ceilDiv(m, 1) == m and m.ceilDiv(m) == 1
  doAssert raises(AssertionDefect, ceilDiv(m, T(0))) and raises(AssertionDefect, floorDiv(m, T(0)))
  when T is SomeSignedInt:
    doAssert gcd(-m, m) == m and lcm(-m, m) == m and lcm(-m, T(-1)) == m
    doAssert raises(OverflowDefect, lcm(m, m - 1))
    doAssert raises(OverflowDefect, ceilDiv(low(T), T(-1))) and raises(OverflowDefect, floorDiv(low(T), T(-1)))
    doAssert ceilDiv(low(T), T(1)) == low(T) and floorDiv(low(T), T(1)) == low(T)
    doAssert ceilDiv(low(T), T(2)) == low(T) div 2 and floorDiv(low(T) + 1, T(2)) == low(T) div 2

proc allTypes() =
  nearMaximum[int8]()
  nearMaximum[int16]()
  nearMaximum[int32]()
  nearMaximum[int64]()
  nearMaximum[int]()
  nearMaximum[uint8]()
  nearMaximum[uint16]()
  nearMaximum[uint32]()
  nearMaximum[uint64]()
  nearMaximum[uint]()

proc overStandard() =
  ## `std/math` を読み込んでいても、このライブラリの `lcm`・`ceilDiv` が選ばれる。
  let (zero, five, four) = (Natural(0), Natural(5), Positive(4))
  doAssert lcm(0, 0) == 0 and lcm(-4, 6) == 12 and lcm(0'i32, 0) == 0 and lcm(-4'i64, 6) == 12
  doAssert ceilDiv(-7, 2) == -3 and ceilDiv(-7'i32, 2) == -3 and ceilDiv(-7'i64, 2) == -3 and (-7).ceilDiv(-2) == 4
  doAssert lcm(zero, zero) == 0 and lcm(zero, 0) == 0 and lcm(five, four) == 20 and lcm(five, -2) == 10
  doAssert ceilDiv(five, four) == 2 and ceilDiv(five, five) == 1 and ceilDiv(five, -3) == -1
  doAssert gcd(zero, zero) == 0 and floorDiv(five, four) == 1

proc sequences() =
  for (values, g, l) in [(newSeq[int](), 0, 1), (@[-7], 7, 7), (@[0, 0], 0, 0), (@[6, 0, -9], 3, 0),
      (@[-4, 6, 10], 2, 60)]:
    doAssert values.gcdAll == g and values.lcmAll == l
    doAssert values.iter.rev.gcdAll == g and values.iter.rev.lcmAll == l
    doAssert gcdAll(values.mapIt(int8(it))) == int8(g) and lcmAll(values.mapIt(int32(it))) == int32(l)
  doAssert [4'u8, 6].gcdAll == 2'u8 and (1 .. 20).lcmAll == 232792560
  var calls = 0
  doAssert (1 .. 3).iter.map(x => (inc calls; x * 6)).gcdAll == 6 and calls == 3
  var rng = initRand(1)
  for _ in 0 ..< 2000:
    var values: seq[int]
    for _ in 0 ..< 4: values.add rng.rand(-12 .. 12)
    var (g, l) = (0, 1)
    for x in values: (g, l) = (bruteGcd(g, x), bruteLcm(l, x))
    doAssert values.gcdAll == g and values.lcmAll == l, $values

proc sources() =
  ## 列を作る式の中にラムダがあっても使え、式は 1 回だけ評価される。
  let k = 2
  let sc = initScanner("6 12 18 7 14 4 6 2 5")
  doAssert sc.readSeq(3, s => s.nextInt * k).gcdAll == 12 and gcdAll(sc.readSeq(2, s => s.nextInt)) == 7
  doAssert lcmAll(sc.ints(2)) == 12 and sc.readSeq(2, s => s.nextInt).lcmAll == 10
  let a = @[4, 6]
  doAssert a.iter.map(x => x * k).gcdAll == 4 and gcdAll(a.iter.map(x => x * k)) == 4
  doAssert lcmAll(a.iter.map(x => (let y = x * k; y))) == 24
  doAssert gcdAll((0 ..< 3).iter.flatMap(i => (1 .. 2).iter.map(j => (i + 1) * j * 5))) == 5
  proc view(values: openArray[int]): (int, int) = (values.gcdAll, values.lcmAll)
  doAssert view(a) == (2, 12) and view([]) == (0, 1)
  doAssert gcdAll([4, 6].toDeque) == 2 and [4, 6].toHashSet.lcmAll == 12
  var total = 0
  doAssert gcdAll(a.mapIt((total += it; it))) == 2 and total == 10

proc gcdAllCost() =
  ## 累積値が大きいままの列で、要素ごとに `gcd` を呼ばない（契約は O(n + log max)）。
  ## release ビルドの手元の計測で、要素ごとに呼ぶ場合の 1/16 ほど。
  const g = 4294967291
  var rng = initRand(3)
  var values: seq[int]
  for _ in 0 ..< 1_000_000: values.add g * rng.rand(1 .. 1 shl 30)
  var (each, whole) = (high(int64), high(int64))
  for _ in 0 ..< 5:
    let start = getMonoTime()
    var expected = 0
    for x in values: expected = gcd(expected, x)
    let middle = getMonoTime()
    doAssert values.gcdAll == expected and expected mod g == 0
    each = min(each, (middle - start).inMicroseconds)
    whole = min(whole, (getMonoTime() - middle).inMicroseconds)
  when defined(release): doAssert whole * 4 < each, $(whole, each)

proc subranges() =
  ## 範囲型は元の整数型に広げて計算する。0 や 1 が範囲に入らなくてもよい。
  type High = range[5 .. 10]
  let none: seq[High] = @[]
  doAssert none.gcdAll == 0 and none.lcmAll == 1
  doAssert [High(6), High(9)].gcdAll == 3 and [High(6), High(9)].lcmAll == 18 and [High(6)].gcdAll is int
  doAssert [Positive(4), Positive(6)].gcdAll == 2 and [Positive(4), Positive(6)].lcmAll == 12
  type Small = range[2'u8 .. 200'u8]
  doAssert [Small(4), Small(6)].iter.gcdAll == 2'u8 and [Small(4), Small(6)].iter.lcmAll is uint8

proc gcdAllLowest() =
  for values in [@[low(int)], @[6, low(int)], @[low(int), 6], @[1, low(int)], @[0, low(int)]]:
    doAssert raises(OverflowDefect, values.gcdAll), $values
  doAssert [-12, 0, 18, -6].gcdAll == 6 and [0, 0, -5].gcdAll == 5 and [-9, 27, 0].gcdAll == 9
  doAssert [high(uint64), high(uint64)].gcdAll == high(uint64) and [0'u8, 12, 200].gcdAll == 4'u8
  doAssert [Natural(4), Natural(0), Natural(6)].gcdAll == 2 and [high(int), -high(int)].gcdAll == high(int)

bytes[int8]()
bytes[uint8]()
allTypes()
overStandard()
sequences()
sources()
subranges()
gcdAllCost()
gcdAllLowest()
