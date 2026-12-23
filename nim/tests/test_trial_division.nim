## 性能の制限時間は、release ビルドで 5 秒、デバッグビルド（ASan）で 60 秒。
import competition
import std/[monotimes, strutils, times]

template check(cond: bool; context: untyped) =
  if not cond: raise newException(AssertionDefect, astToStr(cond) & " " & $context)

template check(cond: bool) = check(cond, "")

template defects(body: untyped): bool =
  try:
    when typeof(body) is void: body
    else: discard body
    false
  except Defect: true

const timeLimit = initDuration(seconds = when defined(release): 5 else: 60)

proc allValues(T: typedesc; upper: int) =
  for v in 0 .. upper:
    var expected: seq[T]
    for d in 1 .. v:
      if v mod d == 0: expected.add T(d)
    let n = T(v)
    let ctx = $T & " " & $v
    check n.isPrime == (expected.len == 2), ctx
    if v == 0: continue
    check n.divisors == expected, ctx
    var (product, last) = (1, 0)
    for (p, e) in n.factorize:
      check p.isPrime and e > 0 and int(p) > last, ctx
      last = int(p)
      for _ in 0 ..< e: product *= int(p)
    check product == v, ctx

proc typeLimits() =
  check factorize(high(uint8)) == @[(3'u8, 1), (5'u8, 1), (17'u8, 1)]
  check divisors(high(uint8)) == @[1'u8, 3, 5, 15, 17, 51, 85, 255]
  check high(int8).isPrime and divisors(high(int8)) == @[1'i8, 127]
  check factorize(high(int16)) == @[(7'i16, 1), (31'i16, 1), (151'i16, 1)]
  check factorize(high(uint16)) == @[(3'u16, 1), (5'u16, 1), (17'u16, 1), (257'u16, 1)]
  check high(int32).isPrime
  check factorize(high(uint32)) == @[(3'u32, 1), (5'u32, 1), (17'u32, 1), (257'u32, 1), (65537'u32, 1)]
  check factorize(high(int)) == @[(7, 2), (73, 1), (127, 1), (337, 1), (92737, 1), (649657, 1)]
  check factorize(high(uint64)) == @[(3'u64, 1), (5'u64, 1), (17'u64, 1), (257'u64, 1), (641'u64, 1), (65537'u64, 1),
    (6700417'u64, 1)]
  check not high(uint64).isPrime and divisors(high(uint64)).len == 128
  check not isPrime(0'u64) and not isPrime(1'i64)
  let square = 999_983 * 999_983
  check not square.isPrime and square.factorize == @[(999_983, 2)] and square.divisors == @[1, 999_983, square]

proc outOfDomain(T: typedesc) =
  check defects(factorize(T(0))) and defects(divisors(T(0))), $T
  when T is SomeSignedInt:
    for n in [T(-1), T(-6), T(-7), low(T)]:
      check defects(isPrime(n)) and defects(factorize(n)) and defects(divisors(n)), $T & " " & $n

proc largeInput() =
  let n = parseInt("999999999989")
  let start = getMonoTime()
  check n.isPrime and n.factorize == @[(n, 1)] and n.divisors == @[1, n]
  let t = getMonoTime() - start
  echo t
  check t < timeLimit, t

allValues(uint32, 2_000)
allValues(int, 2_000)
allValues(int8, 127)
allValues(uint8, 255)
typeLimits()
outOfDomain(int)
outOfDomain(int8)
outOfDomain(int32)
outOfDomain(int64)
outOfDomain(uint8)
outOfDomain(uint64)
largeInput()
