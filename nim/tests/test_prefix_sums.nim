import competition
import fold_contract
import std/[monotimes, random, strutils, times]

type Text = object
  s: string

proc `+`(a, b: Text): Text = Text(s: a.s & b.s)
proc zero(t: typedesc[Text]): Text = Text(s: "")

type Bag = object
  data: seq[int]

template iter(b: Bag): untyped = b.data.iter

proc prefixSumsSources() =
  let values = @[3, -5, 4]
  doAssert values.prefixSums == @[0, 3, -2, 2]
  doAssert prefixSums(values) == @[0, 3, -2, 2]
  doAssert [3, -5, 4].prefixSums == @[0, 3, -2, 2]
  doAssert values.toOpenArray(1, 2).prefixSums == @[0, -5, -1]
  doAssert (1 .. 4).prefixSums == @[0, 1, 3, 6, 10]
  doAssert Bag(data: @[1, 2]).prefixSums == @[0, 1, 3]
  doAssert newSeq[int]().prefixSums == @[0]
  doAssert @[7].prefixSums == @[0, 7]
  doAssert values.prefixSums(10) == @[10, 13, 8, 12]
  let evens = (1 .. 5).iter.map(x => x * 2).filter(x => x mod 4 == 0).chain([10])
  doAssert evens.prefixSums == @[0, 4, 12, 22]
  doAssert "3 1 4".splitWhitespace.iter.map(parseInt).prefixSums == @[0, 3, 4, 8]

proc prefixSumsElementTypes() =
  let texts = ["a", "b", "c"].iter.map(s => Text(s: s))
  let expected = ["", "a", "ab", "abc"].iter.map(s => Text(s: s)).collect
  doAssert texts.prefixSums == expected
  doAssert texts.prefixSums(Text(s: "x"))[3] == Text(s: "xabc")
  doAssert [255'u8, 2].prefixSums == @[0'u8, 255, 1]
  doAssert [1'i64, 2].prefixSums == @[0'i64, 1, 3]
  doAssert [Mint.init(-1), Mint.init(3)].prefixSums == @[Mint.init(0), Mint.init(-1), Mint.init(2)]
  doAssertRaises(Defect): discard [high(int), 1].prefixSums

proc readsInputOnce() =
  var calls: seq[int]
  doAssert (0 ..< 3).iter.map(x => (calls.add x; x)).prefixSums == @[0, 0, 1, 3]
  doAssert calls == @[0, 1, 2]
  calls.setLen 0
  discard initPrefixSums((0 ..< 3).iter.map(x => (calls.add x; x)), Additive[int]())
  doAssert calls == @[0, 1, 2]

proc prefixSumsMatchNaive() =
  for values in [@[], @[0], @[3, -5, 4], @[-2, 0, -6, 7, 1]]:
    let sums = values.prefixSums
    doAssert sums.len == values.len + 1
    for l in 0 .. values.len:
      var expected = 0
      for r in l .. values.len:
        if r > l: expected += values[r - 1]
        doAssert sums[r] - sums[l] == expected, "values=" & $values & " l=" & $l & " r=" & $r

proc check[M, V](m: M; values: seq[V]) =
  let a = initPrefixSums(values, m)
  a.checkReads(values)
  a.checkFold(m, values)

proc fixedRangesAndOrder() =
  let numbers = @[3, -6, 0, 1, 9]
  let functions = [(2, 0), (1, 1), (3, 4), (1, 0), (5, 7)].iter.map((a, b) => (Mint.init(a), Mint.init(b))).collect
  for n in [0, 1, 2, 3, 5]:
    check(Additive[int](), numbers[0 ..< n])
    check(Additive[Mint](), numbers.iter.take(n).map(x => Mint.init(x)).collect)
    check(Affine(), functions[0 ..< n])
  let a = initPrefixSums(functions, Affine())
  doAssert a.fold(0 ..< 2) == (Mint.init(2), Mint.init(1))
  doAssert a.fold(1 ..< 3) == (Mint.init(3), Mint.init(7))

proc randomRanges() =
  const seed = 150
  var rng = initRand(seed)
  for round in 0 ..< 210:
    let n = round mod 21
    var numbers: seq[int]
    var functions: seq[(Mint, Mint)]
    for _ in 0 ..< n:
      numbers.add rng.rand(-2_000_000_000 .. 2_000_000_000)
      functions.add (Mint.init(rng.rand(1 .. 998244352)), Mint.init(rng.rand(998244352)))
    check(Additive[int](), numbers)
    check(Additive[Mint](), numbers.iter.map(x => Mint.init(x)).collect)
    check(Affine(), functions)

proc signedBoundariesAndCopies() =
  doAssert initPrefixSums([1, high(int) - 1], Additive[int]()).fold == high(int)
  var a = initPrefixSums([1, low(int), high(int)], Additive[int]())
  doAssert a.fold(1 ..< 2) == low(int)
  doAssert a.fold(2 .. ^1) == high(int)
  let copy = a
  a = initPrefixSums([5], Additive[int]())
  doAssert copy.values == @[1, low(int), high(int)] and copy.fold == 0
  var values = copy.values
  values[0] = 2
  doAssert copy[0] == 1
  doAssert not compiles(a[0] = 2)
  doAssert not compiles(a.set(0, 2))
  doAssert compiles(initPrefixSums([1], Additive[int]()))
  doAssert not compiles(initPrefixSums([1], Max[int]()))
  doAssert not compiles(initPrefixSums([1'u], Additive[uint]()))
  doAssert compiles(a.fold(0 .. 0)) and not compiles(a.fold('a' .. 'b')) and not compiles(a.fold(0.0 .. 1.0))
  doAssert a.fold(0'u .. 0'u) == 5 and a.fold(Natural(0) .. Natural(0)) == 5
  doAssertRaises(Defect): discard a.fold(0'u64 .. high(uint64))
  doAssertRaises(Defect): discard a.fold(0'u64 .. 1'u64 shl 63)
  doAssert initPrefixSums([1, 2], Additive[int]()).entries.map((i, x) => i * x).sum == 2

proc operationCountsWithoutCopies() =
  for n in [0, 1, 17]:
    var reads = 0
    resetCalls()
    let a = initPrefixSums((0 ..< n).iter.map(_ => (inc reads; Unique(value: 1))), Counting())
    doAssert reads == n
    doAssert (identityCalls, opCalls, invCalls) == (1, n, 0)
    doAssert a.len == n and a.isEmpty == (n == 0)
    for i in 0 ..< n: doAssert a[i].value == 1 and a.hasKey(i)
    doAssert (identityCalls, opCalls, invCalls) == (1, n, 0)
    for i, (l, r) in [(0, 0), (0, n), (n div 2, n), (n, n)]:
      doAssert a.fold(l ..< r).value == r - l
      doAssert (identityCalls, opCalls, invCalls) == (1, n + i + 1, i + 1)

proc largeInput() =
  ## 長さ・照会とも 50 万。上限は、並行する処理の負荷を見込んで release で 5 秒、ASan 付きのデバッグビルドで 20 秒。
  const n = 500_000
  let start = getMonoTime()
  let a = initPrefixSums((0 ..< n).iter.map(i => (Mint.init(2), Mint.init(1 - i))), Affine())
  var powers = @[one(Mint)]
  for i in 0 ..< n: powers.add powers[i] * 2
  for l in 0 ..< n:
    let (p, q) = a.fold(l .. ^1)
    doAssert p * (l + 1) + q == powers[n - l] + n, "l=" & $l
  let elapsed = getMonoTime() - start
  doAssert elapsed < initDuration(seconds = when defined(release): 5 else: 20), $elapsed

prefixSumsSources()
prefixSumsElementTypes()
readsInputOnce()
prefixSumsMatchNaive()
fixedRangesAndOrder()
randomRanges()
signedBoundariesAndCopies()
operationCountsWithoutCopies()
largeInput()
