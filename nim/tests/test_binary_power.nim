import competition
import std/[monotimes, random, times]

type
  Affine = object
    scale, shift: int
  MatMul = object
    size: int
  Counts = ref object
    identities, operations: int
  Counted = object
    counts: Counts
  Big = object
    data: array[20, int]
  BigShift = object

proc one(t: typedesc[Affine]): Affine = Affine(scale: 1, shift: 0)
proc `*`(a, b: Affine): Affine =
  ## `b` を適用してから `a` を適用する合成。
  Affine(scale: a.scale * b.scale mod 97, shift: (a.scale * b.shift + a.shift) mod 97)

proc identity(m: MatMul): seq[int] =
  for i in 0 ..< m.size * m.size: result.add ord(i div m.size == i mod m.size)
proc op(m: MatMul; a, b: seq[int]): seq[int] =
  result = newSeq[int](a.len)
  for i in 0 ..< m.size:
    for j in 0 ..< m.size:
      for k in 0 ..< m.size: result[i * m.size + j] += a[i * m.size + k] * b[k * m.size + j]
      result[i * m.size + j] = result[i * m.size + j] mod 97

proc identity(m: Counted): int =
  inc m.counts.identities
proc op(m: Counted; a, b: int): int =
  inc m.counts.operations
  a + b

proc identity(m: BigShift): Big =
  for i in 0 ..< 20: result.data[i] = i
proc op(m: BigShift; a, b: Big): Big =
  ## 置換の合成。返り値の場所が引数と重なると壊れる。
  for i in 0 ..< 20: result.data[i] = b.data[a.data[i]]

template raises(body: untyped): bool =
  block:
    var raised = false
    try: discard body
    except AssertionDefect: raised = true
    raised

proc edges() =
  for (base, e, expected) in [(0, 0, 1), (0, 1, 0), (-3, 1, -3), (-3, 4, 81), (-3, 5, -243),
      (-1, high(int) - 1, 1), (-1, high(int), -1), (1, high(int), 1), (2, 62, 1 shl 62)]:
    doAssert binaryPowMul(base, e) == expected and binaryPow(base, e, Multiplicative[int]()) == expected
    var (p, q) = (initBinaryPowerMul(base), initBinaryPower(base, Multiplicative[int]()))
    doAssert p.pow(e) == expected and q.pow(e) == expected and p.pow(e) == expected
  doAssert binaryPowMul(2'u64, 63) == 1'u64 shl 63
  doAssert binaryPow(7, 5, Additive[int64]()) == 35'i64
  doAssert not compiles(initBinaryPower(1.5, Additive[int]())) and not compiles(binaryPow(1.5, 2, Additive[int]()))
  doAssert not compiles(initBinaryPower(5'i64, Additive[int8]())) and compiles(initBinaryPower(5'i8, Additive[int]()))
  doAssert raises(binaryPowMul(2, -1))
  doAssert raises(binaryPow(2, low(int), Additive[int]()))
  var p = initBinaryPowerMul(2)
  doAssert raises(p.pow(-1))

proc integers() =
  var rng = initRand(1)
  for _ in 0 ..< 200:
    let base = uint64(rng.rand(6))
    var p = initBinaryPowerMul(base)
    var q = initBinaryPower(base, Multiplicative[uint64]())
    for _ in 0 ..< 8:
      let e = rng.rand(22)
      var expected = 1'u64
      for _ in 0 ..< e: expected *= base
      doAssert p.pow(e) == expected and q.pow(e) == expected and binaryPowMul(base, e) == expected, $(base, e)

proc affines() =
  let base = Affine(scale: 2, shift: 3)
  let translation = Affine(scale: 1, shift: 1)
  doAssert base * translation != translation * base
  doAssert binaryPowMul(base, 3) == Affine(scale: 8, shift: 21)
  var rng = initRand(2)
  for _ in 0 ..< 200:
    let base = Affine(scale: rng.rand(96), shift: rng.rand(96))
    var p = initBinaryPowerMul(base)
    for _ in 0 ..< 8:
      let e = rng.rand(64)
      var expected = one(Affine)
      for _ in 0 ..< e: expected = expected * base
      doAssert p.pow(e) == expected and binaryPowMul(base, e) == expected, $(base, e)

proc matrices() =
  let m = MatMul(size: 2)
  let fibonacci = @[1, 1, 1, 0]
  doAssert binaryPow(fibonacci, 10, m) == @[89, 55, 55, 34]
  doAssert binaryPow(fibonacci, 0, m) == @[1, 0, 0, 1]
  doAssert fibonacci == @[1, 1, 1, 0]
  doAssert op(m, @[1, 1, 0, 1], @[0, 1, 1, 0]) != op(m, @[0, 1, 1, 0], @[1, 1, 0, 1])
  var rng = initRand(3)
  for _ in 0 ..< 100:
    let m = MatMul(size: rng.rand(1 .. 4))
    var base: seq[int]
    for _ in 0 ..< m.size * m.size: base.add rng.rand(96)
    var p = initBinaryPower(base, m)
    for _ in 0 ..< 4:
      let e = rng.rand(39)
      var expected = identity(m)
      for _ in 0 ..< e: expected = op(m, expected, base)
      doAssert p.pow(e) == expected and binaryPow(base, e, m) == expected, $(base, e)

proc largeValues() =
  var base: Big
  for i in 0 ..< 20: base.data[i] = (i * 3 + 1) mod 20
  var p = initBinaryPower(base, BigShift())
  var expected = identity(BigShift())
  for e in 0 .. 70:
    doAssert p.pow(e) == expected and binaryPow(base, e, BigShift()) == expected, $e
    expected = op(BigShift(), expected, base)

proc operationCounts() =
  let counts = Counts()
  let m = Counted(counts: counts)
  template check(value, expected, wantIdentities, wantOperations: int) =
    (counts.identities, counts.operations) = (0, 0)
    doAssert value == expected
    doAssert (counts.identities, counts.operations) == (wantIdentities, wantOperations), $(counts[], expected)
  check binaryPow(1, 0, m), 0, 1, 0
  check binaryPow(1, 1, m), 1, 1, 1
  check binaryPow(1, 13, m), 13, 1, 3 + 3
  check binaryPow(1, high(int), m), high(int), 1, 62 + 63
  (counts.identities, counts.operations) = (0, 0)
  var p = initBinaryPower(1, m)
  doAssert (counts.identities, counts.operations) == (0, 0)
  check p.pow(0), 0, 1, 0
  check p.pow(13), 13, 1, 3 + 3
  check p.pow(6), 6, 1, 2
  check p.pow(high(int)), high(int), 1, 59 + 63
  check p.pow(1 shl 62), 1 shl 62, 1, 1

proc performance() =
  ## Rust 版の `measure_fixed_base_reuse` と同じ入力。release ビルドで合計 1 秒以内。手元では約 15 ms。
  const first = 1_000_000_000_000_000_000
  let base = Affine(scale: 37, shift: 19)
  var p = initBinaryPowerMul(base)
  doAssert p.pow(first) == binaryPowMul(base, first)
  var (cached, single) = (newSeq[Affine](20_000), newSeq[Affine](20_000))
  let start = getMonoTime()
  for i in 0 ..< 20_000: cached[i] = p.pow(first - i - 1)
  let middle = getMonoTime()
  for i in 0 ..< 20_000: single[i] = binaryPowMul(base, first - i - 1)
  let finish = getMonoTime()
  doAssert cached == single
  when defined(release): doAssert (finish - start).inMilliseconds < 1000
  when defined(measure):
    echo "cached ", (middle - start).inMicroseconds, " us, single ", (finish - middle).inMicroseconds, " us"

edges()
integers()
affines()
matrices()
largeValues()
operationCounts()
performance()
