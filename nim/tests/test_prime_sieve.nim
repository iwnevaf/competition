## 性能の制限時間は 5 秒で、release ビルドだけで確かめる。
## 全探索は release ビルドで行い、デバッグビルドでは間引く。
import competition
import std/[monotimes, times]

template check(cond: bool; context: untyped) =
  if not cond: raise newException(AssertionDefect, astToStr(cond) & " " & $context)

template check(cond: bool) = check(cond, "")

template defects(body: untyped): bool =
  try:
    when typeof(body) is void: body
    else: discard body
    false
  except Defect: true

const
  timeLimit = initDuration(seconds = 5)
  limitStep = when defined(release): 1 else: 9
  valueStep = when defined(release): 1 else: 13

proc build(S: typedesc[BitSieve]; n: int): BitSieve = initBitSieve(n)
proc build(S: typedesc[SpfSieve]; n: int): SpfSieve = initSpfSieve(n)

proc ascending(factors: openArray[(int, int)]): bool =
  for i in 1 ..< factors.len:
    if factors[i - 1][0] >= factors[i][0]: return false
  true

proc product(factors: openArray[(int, int)]): int =
  result = 1
  for (p, e) in factors:
    for _ in 0 ..< e: result *= p

proc smallLimits(S: typedesc; naive: seq[seq[int]]) =
  for limit in countup(0, 200, limitStep):
    let s = S.build(limit)
    var primes: seq[int]
    for n in 2 .. limit:
      if naive[n].len == 2: primes.add n
    check s.limit == limit and s.primes == primes and primesUpTo(limit) == primes, limit
    for n in 0 .. limit * limit:
      let ctx = (limit, n)
      let factor = if n > 1: some(naive[n][1]) else: none(int)
      check s.smallestPrimeFactor(n) == factor, ctx
      check s.isPrime(n) == (factor == some(n)), ctx
      if n == 0: continue
      let factors = s.factorize(n)
      check factors.ascending and factors.product == n, ctx
      for (p, e) in factors: check e > 0 and naive[p].len == 2, ctx
      check s.divisors(n) == naive[n], ctx

proc sameAsFree(s: BitSieve | SpfSieve; n: int) =
  let ctx = (s.limit, n)
  let factors = factorize(n)
  check s.factorize(n) == factors, ctx
  check s.divisors(n) == divisors(n), ctx
  check s.isPrime(n) == isPrime(n), ctx
  check s.smallestPrimeFactor(n) == (if n == 1: none(int) else: some(factors[0][0])), ctx

proc againstFree(S: typedesc) =
  for limit in [317, 100_000]:
    let s = S.build(limit)
    for n in countup(1, 100_000, valueStep):
      s.sameAsFree(n)
      check s.factorize(n).product == n, n
  let s = S.build(100_000)
  var state = 47'u64
  for i in 0 ..< 2_000:
    state = state * 6_364_136_223_846_793_005'u64 + 1
    let r = int(state shr 16)
    s.sameAsFree(if i mod 2 == 0: 99_000 + r mod 2_000 else: 1 + r mod 10_000_000_000)
  for limit in [316, 317, 318, 100_000]:
    let s = S.build(limit)
    let largest = s.primes[^1]
    for n in [limit - 1, limit, limit + 1, largest * largest, limit * limit - 1, limit * limit]: s.sameAsFree(n)
  for limit in [65_535, 65_536, 65_537]:
    let s = S.build(limit)
    s.sameAsFree(limit * limit)
    check not s.isPrime(limit * limit)

proc manyDivisors(S: typedesc) =
  let n = 735_134_400
  let divs = S.build(30_000).divisors(n)
  check divs.len == 1344
  for i, d in divs: check n mod d == 0 and (i == 0 or divs[i - 1] < d), d

proc outOfRange(S: typedesc) =
  for limit in [0, 1, 2, 3, 10, 100_000]:
    let s = S.build(limit)
    for n in [limit * limit + 1, high(int), -1, low(int)]:
      check defects(s.isPrime(n)), (limit, n)
      check defects(s.smallestPrimeFactor(n)), (limit, n)
      check defects(s.factorize(n)), (limit, n)
      check defects(s.divisors(n)), (limit, n)
    check defects(s.factorize(0)) and defects(s.divisors(0)), limit
  check defects(S.build(-1)) and defects(S.build(low(int)))

proc largeInputs(S: typedesc) =
  var start = getMonoTime()
  block:
    let s = S.build(10_000_000)
    check s.primes.len == 664_579
    var results: seq[seq[(int, int)]]
    for n in 9_800_001 .. 10_000_000: results.add s.factorize(n)
    let t = getMonoTime() - start
    echo S, " 10^7: ", t
    when defined(release): check t < timeLimit, t
    for i, factors in results:
      check factors.ascending and factors.product == 9_800_001 + i, i
      for (p, _) in factors: check s.isPrime(p), p
  var values = @[1_000_000_000_000.int]
  for i in 0 ..< 100: values.add 999_999_999_989 - i
  start = getMonoTime()
  let s = S.build(1_000_000)
  var results: seq[seq[(int, int)]]
  for n in values: results.add s.factorize(n)
  let t = getMonoTime() - start
  echo S, " 10^12: ", t
  when defined(release): check t < timeLimit, t
  for i, n in values: check results[i] == factorize(n), n

proc temporaries(S: typedesc) =
  ## 一時的な篩から取り出した素数の列を回せる。
  check S.build(30).primes.iter.sum == 129
  check S.build(30).primes.iter.rev.take(2).collect == @[29, 23]
  let primes = S.build(10).primes
  check primes == @[2, 3, 5, 7]

var naive = newSeq[seq[int]](40_001)
for d in 1 .. 40_000:
  for n in countup(d, 40_000, d): naive[n].add d
naive[1] = @[1]

template contract(S: typedesc) =
  S.smallLimits(naive)
  S.againstFree
  S.manyDivisors
  S.outOfRange
  S.largeInputs
  S.temporaries
contract BitSieve
contract SpfSieve
check defects(initSpfSieve(int(high(uint32)) + 1))
check defects(primesUpTo(-1))
for limit in 0 .. 2_000:
  check primesUpTo(limit) == (0 .. limit).iter.filter(n => isPrime(n)).collect, limit
