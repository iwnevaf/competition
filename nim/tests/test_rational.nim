## 性能の制限時間は 1 秒で、release ビルドだけで確かめる。
## 最後に自分自身を `-d:danger` でも実行し、桁あふれの検出が消えないことを確かめる。
import competition
import std/[algorithm, hashes, math, monotimes, os, osproc, sets, strutils, tables, times]

type
  Q = Rational[int]
  L = LazyRational[int]
  Big = tuple[neg: bool, hi, lo: uint64]

const
  M = high(int)
  timeLimit = initDuration(seconds = 1)
  pairStep = when defined(release): 1 else: 7

template check(cond: bool; context: untyped) =
  if not cond: raise newException(AssertionDefect, astToStr(cond) & " " & $context)

template check(cond: bool) = check(cond, "")

template defects(body: untyped): bool =
  try:
    when typeof(body) is void: body
    else: discard body
    false
  except Defect: true

proc parts[T](x: Rational[T] | LazyRational[T]): (int, int) = (int(x.numer), int(x.denom))

proc brute(num, den: int): (int, int) =
  var (a, b) = (abs(num), abs(den))
  while b != 0: (a, b) = (b, a mod b)
  if den < 0: (-num div a, -den div a) else: (num div a, den div a)

proc ceilOf(num, den: int): int = -floorDiv(-num, den)

proc next(s: var uint64): uint64 =
  s = s xor s shl 13
  s = s xor s shr 7
  s = s xor s shl 17
  s

proc signed(s: var uint64; bits: int): int =
  ## 絶対値が `2^bits` 未満で、ビット長もばらつく値。
  let length = int(s.next mod uint64(bits)) + 1
  result = int(s.next shr (64 - length))
  if s.next mod 2 == 1: result = -result

proc nonzero(s: var uint64; bits: int): int =
  while result == 0: result = s.signed(bits)

proc mul(a, b: int): Big =
  ## 64 ビットの演算だけで求める 128 ビットの積。
  let (x, y) = (uint64(abs(a)), uint64(abs(b)))
  const low32 = 0xffffffff'u64
  let (x0, x1, y0, y1) = (x and low32, x shr 32, y and low32, y shr 32)
  let mid = x1 * y0 + (x0 * y0 shr 32)
  let mid2 = x0 * y1 + (mid and low32)
  ((a < 0) != (b < 0), x1 * y1 + (mid shr 32) + (mid2 shr 32), mid2 shl 32 or (x0 * y0 and low32))

proc compareAbs(x, y: Big): int = cmp((x.hi, x.lo), (y.hi, y.lo))

proc add(x, y: Big): Big =
  if x.neg == y.neg:
    let lo = x.lo + y.lo
    return (x.neg, x.hi + y.hi + uint64(ord(lo < x.lo)), lo)
  if compareAbs(x, y) < 0: return add(y, x)
  (x.neg, x.hi - y.hi - uint64(ord(x.lo < y.lo)), x.lo - y.lo)

proc compare(x, y: Big): int =
  let d = add(x, (not y.neg, y.hi, y.lo))
  if d.hi == 0 and d.lo == 0: 0 elif d.neg: -1 else: 1

proc divMod(x: Big; g: int): (Big, int) =
  var (q, r) = ((neg: x.neg, hi: 0'u64, lo: 0'u64), 0'u64)
  for i in countdown(127, 0):
    let bit = if i >= 64: x.hi shr (i - 64) and 1 else: x.lo shr i and 1
    r = r shl 1 or bit
    let one = uint64(ord(r >= uint64(g)))
    if one == 1: r -= uint64(g)
    q.hi = q.hi shl 1 or q.lo shr 63
    q.lo = q.lo shl 1 or one
  (q, int(r))

proc fits(num, den: Big): Option[(int, int)] =
  if num.hi == 0 and den.hi == 0 and num.lo <= uint64(M) and den.lo <= uint64(M):
    result = some(((if num.neg: -int(num.lo) else: int(num.lo)), int(den.lo)))

proc sumOf(x, y: (int, int)): Option[(int, int)] =
  let g = gcd(x[1], y[1])
  let t = add(mul(x[0], y[1] div g), mul(y[0], x[1] div g))
  let g2 = gcd(t.divMod(g)[1], g)
  fits(t.divMod(g2)[0], mul(x[1] div g, y[1] div g2))

proc productOf(x, y: (int, int)): Option[(int, int)] =
  let (g1, g2) = (gcd(x[0], y[1]), gcd(y[0], x[1]))
  fits(mul(x[0] div g1, y[0] div g2), mul(x[1] div g2, y[1] div g1))

template same(value: untyped; expected: Option[(int, int)]; context: untyped) =
  ## 収まるなら値が一致し、収まらないなら `Defect` になる。
  if expected.isSome: check parts(value) == expected.get, context
  else: check defects(value), context

proc bigArithmetic() =
  check mul(M, M) == (false, 0x3fffffffffffffff'u64, 1'u64)
  check mul(-(1 shl 40), 1 shl 40) == (true, 1'u64 shl 16, 0'u64)
  check add(mul(M, M), mul(-M, M - 1)) == (false, 0'u64, uint64(M))
  check compare(mul(M - 1, M - 1), mul(M, M - 2)) == 1
  check mul(M, M).divMod(M) == ((false, 0'u64, uint64(M)), 0)
  check add(mul(M, 3), mul(1, 2)).divMod(M) == ((false, 0'u64, 3'u64), 2)

proc construction() =
  var q: Q
  var l: L
  check q == zero(Q) and l == zero(L) and parts(q) == (0, 1) and parts(l) == (0, 1)
  check newSeq[Q](3) == @[zero(Q), zero(Q), zero(Q)] and hash(q) == hash(initRational(0, -9))
  check q + 1 == one(Q) and l * 5 == zero(L)
  check parts(initRational(1, -2)) == (-1, 2) and parts(initLazyRational(1, -2)) == (-1, 2)
  check parts(initLazyRational(-6, -4)) == (6, 4) and parts(initLazyRational(0, -3)) == (0, 3)
  for d in [5, -3, 1]:
    check parts(initRational(0, d)) == (0, 1) and initLazyRational(0, d) == zero(L)
  check 7.toRational == initRational(7, 1) and (-3).toRational == initRational(6, -2)
  check 7.toLazyRational == initLazyRational(7, 1) and (-3).toLazyRational == initLazyRational(6, -2)
  for (x, y) in [(initRational(2, 4), initRational(1, 2)), (initRational(-6, -4), initRational(3, 2)),
      (initRational(10, -15), initRational(-2, 3))]:
    check x == y and hash(x) == hash(y) and parts(x) == parts(y)
  check {initRational(1, 2): 3}.toTable[initRational(-2, -4)] == 3
  check [initRational(1, 2), initRational(2, 4), initRational(1, 3)].toHashSet.len == 2
  let (x, y) = (initLazyRational(2, 4), initLazyRational(1, 2))
  check x == y and cmp(x, y) == 0 and not (x != y) and not (x < y) and x <= y and parts(x) == (2, 4)
  check initLazyRational(2, 4) != initLazyRational(2, 3)
  check $initRational(-6, 4) == "-3/2" and $3.toRational == "3/1" and $initRational(0, -7) == "0/1"
  check $initLazyRational(2, -4) == "-2/4" and $3.toLazyRational == "3/1" and $initLazyRational(0, -7) == "0/7"
  static:
    doAssert compiles(hash(default(Q))) and compiles({default(Q): 1}.toTable)
    doAssert not compiles(hash(default(L)))
    doAssert not compiles({default(L): 1}.toTable)
    doAssert not compiles([default(L)].toHashSet)
    doAssert not compiles(initRational(1'u32, 2'u32))
    doAssert not compiles(default(Q) == default(L))
    doAssert not compiles(default(Q) < default(L))
    doAssert not compiles(default(Q) + default(L))

proc zeroDenominator() =
  check checkedRational(1, 0).isNone and checkedRational(0, 0).isNone
  check checkedLazyRational(1, 0).isNone and checkedLazyRational(0, 0).isNone
  check checkedRational(2, -4) == some(initRational(-1, 2)) and parts(checkedLazyRational(2, -4).get) == (-2, 4)
  check defects(initRational(1, 0)) and defects(initRational(0, 0))
  check defects(initLazyRational(1, 0)) and defects(initLazyRational(0, 0))
  template dividing(x, z: untyped) =
    check defects(x / z) and defects(x / 0) and defects(z.recip)
    var y = x
    check defects(y /= 0)
    y = x
    check defects(y /= z)
  dividing(initRational(1, 2), zero(Q))
  dividing(initLazyRational(1, 2), zero(L))
  dividing(initLazyRational(1, 2), initLazyRational(0, 5))

proc smallUnary() =
  for num in -30 .. 30:
    for den in -30 .. 30:
      if den == 0: continue
      let ctx = (num, den)
      let (x, l) = (initRational(num, den), initLazyRational(num, den))
      let e = brute(num, den)
      let r = if den < 0: (-num, -den) else: (num, den)
      check parts(x) == e and parts(l) == r, ctx
      check x.floor == floorDiv(num, den) and l.floor == floorDiv(num, den), ctx
      check x.ceil == ceilOf(num, den) and l.ceil == ceilOf(num, den), ctx
      check parts(-x) == (-e[0], e[1]) and parts(-l) == (-r[0], r[1]), ctx
      check parts(x.abs) == (abs(e[0]), e[1]) and parts(l.abs) == (abs(r[0]), r[1]), ctx
      if num != 0:
        check parts(x.recip) == brute(den, num), ctx
        check parts(l.recip) == (if r[0] > 0: (r[1], r[0]) else: (-r[1], -r[0])), ctx
      check parts(l.reduce) == e and l.reduce == l, ctx
      check parts(l.toRational) == e and parts(x.toLazyRational) == e, ctx
      check x.toLazyRational.toRational == x and x.toLazyRational == l, ctx

proc compareAll(x, y: Q | L; expected: int; context: auto) =
  check cmp(x, y) == expected and cmp(y, x) == -expected, context
  check (x < y) == (expected < 0) and (x <= y) == (expected <= 0) and (x == y) == (expected == 0), context
  check (x > y) == (expected > 0) and (x >= y) == (expected >= 0), context

proc smallBinary() =
  var seen: HashSet[Q]
  var values: seq[(int, int)]
  for num in -30 .. 30:
    for den in 1 .. 30: values.add (num, den)
  for i, (a, b) in values:
    let (x, l) = (initRational(a, b), initLazyRational(a, b))
    let isNew = not seen.containsOrIncl(x)
    for j in countup(i mod pairStep, values.high, pairStep):
      let (c, d) = values[j]
      let (y, m) = (initRational(c, d), initLazyRational(c, d))
      let order = cmp(a * d, c * b)
      template ctx: untyped = (a, b, c, d)
      check parts(l + m) == (a * d + c * b, b * d), ctx
      check parts(l - m) == (a * d - c * b, b * d), ctx
      check parts(l * m) == (a * c, b * d), ctx
      if c != 0: check parts(l / m) == (if c > 0: (a * d, b * c) else: (-a * d, -b * c)), ctx
      compareAll(l, m, order, ctx)
      if not isNew or gcd(c, d) != 1: continue
      check parts(x + y) == brute(a * d + c * b, b * d), ctx
      check parts(x - y) == brute(a * d - c * b, b * d), ctx
      check parts(x * y) == brute(a * c, b * d), ctx
      if c != 0: check parts(x / y) == brute(a * d, b * c), ctx
      compareAll(x, y, order, ctx)

proc integerOperands() =
  template assigns(x, n, q: untyped; ctx: untyped) =
    for (op, same) in [(0, true), (1, true), (2, true), (3, n != 0)]:
      if not same: continue
      var (y, z) = (x, x)
      let expected =
        case op
        of 0: x + n
        of 1: x - n
        of 2: x * n
        else: x / n
      case op
      of 0: y += n; z += q
      of 1: y -= n; z -= q
      of 2: y *= n; z *= q
      else: y /= n; z /= q
      check parts(y) == parts(expected) and parts(z) == parts(expected), ctx
  for num in -12 .. 12:
    for den in 1 .. 12:
      let (x, l) = (initRational(num, den), initLazyRational(num, den))
      for n in -12 .. 12:
        let ctx = (num, den, n)
        check parts(x + n) == brute(num + n * den, den) and parts(l + n) == (num + n * den, den), ctx
        check parts(x - n) == brute(num - n * den, den) and parts(l - n) == (num - n * den, den), ctx
        check parts(x * n) == brute(num * n, den) and parts(l * n) == (num * n, den), ctx
        if n != 0:
          check parts(x / n) == brute(num, den * n), ctx
          check parts(l / n) == (if n > 0: (num, den * n) else: (-num, -den * n)), ctx
        assigns(x, n, n.toRational, ctx)
        assigns(l, n, n.toLazyRational, ctx)

proc assignOperandTypes() =
  ## 複合代入は、二項演算と同じ型の整数を受ける。
  proc run[R, I](x: R; n: I) =
    var y = x
    y += n
    check y == x + n, $I
    y = x
    y -= n
    check y == x - n, $I
    y = x
    y *= n
    check y == x * n, $I
    y = x
    y /= n
    check y == x / n, $I
  template all(make: untyped) =
    run(make(5, 7), 3)
    run(make(5, 7), 3'i8)
    run(make(5, 7), 3'i16)
    run(make(5, 7), 3'i32)
    run(make(5, 7), 3'i64)
    run(make(5'i64, 7'i64), 3)
    run(make(5'i64, 7'i64), 3'i32)
    run(make(5'i64, 7'i64), 3'i64)
    run(make(5'i32, 7'i32), 3'i32)
    run(make(5'i32, 7'i32), 3'i16)
    var x = make(5'i32, 7'i32)
    let wide = 3'i64
    check compiles(x + wide) == compiles(x += wide), ""
  all(initRational)
  all(initLazyRational)

proc randomWide() =
  for seed in 1'u64 .. 20'u64:
    var s = seed * 0x9e3779b97f4a7c15'u64 or 1
    for k in 0 ..< 2_000:
      var (a, b) = (s.signed(63), s.nonzero(63))
      var (c, d) = (s.signed(63), s.nonzero(63))
      case k mod 4
      of 1:
        ## 分母に大きな共通因数を持たせる。
        let g = s.nonzero(40)
        b = g * s.nonzero(23)
        d = g * s.nonzero(23)
      of 2:
        ## 交差約分で小さくなる積。
        c = b
        if a != 0: d = a
      of 3:
        a = s.signed(31)
        b = s.nonzero(31)
        c = s.signed(31)
        d = s.nonzero(31)
      else: discard
      let ctx = (seed, k, a, b, c, d)
      let (x, y) = (initRational(a, b), initRational(c, d))
      let (px, py) = (brute(a, b), brute(c, d))
      check parts(x) == px and parts(y) == py, ctx
      let order = compare(mul(px[0], py[1]), mul(py[0], px[1]))
      compareAll(x, y, order, ctx)
      compareAll(x, x, 0, ctx)
      compareAll(initLazyRational(a, b), initLazyRational(c, d), order, ctx)
      same(x + y, sumOf(px, py), ctx)
      same(x - y, sumOf(px, (-py[0], py[1])), ctx)
      same(x * y, productOf(px, py), ctx)
      if c != 0: same(x / y, productOf(px, if py[0] < 0: (-py[1], -py[0]) else: (py[1], py[0])), ctx)
      same(x + c, sumOf(px, (c, 1)), ctx)
      same(x - c, sumOf(px, (-c, 1)), ctx)
      same(x * c, productOf(px, (c, 1)), ctx)
      let (l, m) = (initLazyRational(a, b), initLazyRational(c, d))
      let (pl, pm) = (parts(l), parts(m))
      let den = mul(pl[1], pm[1])
      same(l + m, fits(add(mul(pl[0], pm[1]), mul(pm[0], pl[1])), den), ctx)
      same(l - m, fits(add(mul(pl[0], pm[1]), mul(-pm[0], pl[1])), den), ctx)
      same(l * m, fits(mul(pl[0], pm[0]), den), ctx)
      same(l * c, fits(mul(pl[0], c), mul(pl[1], 1)), ctx)

proc randomNarrow[T](t: typedesc[T]) =
  ## 狭い型の全域で、結果が収まるかどうかも含めて `int` の計算と比べる。
  const top = int(high(T))
  var s = 0x2545f4914f6cdd1d'u64
  proc fit(num, den: int): Option[(int, int)] =
    if abs(num) <= top and den <= top: result = some((num, den))
  proc reduced(num, den: int): Option[(int, int)] =
    let (n, d) = brute(num, den)
    fit(n, d)
  let bits = sizeof(T) * 8 - 1
  for k in 0 ..< 20_000:
    let (a, b) = (s.signed(bits), abs(s.nonzero(bits)))
    let (c, d) = (s.signed(bits), abs(s.nonzero(bits)))
    template ctx: untyped = ($T, a, b, c, d)
    let (l, m) = (initLazyRational(T(a), T(b)), initLazyRational(T(c), T(d)))
    let (x, y) = (initRational(T(a), T(b)), initRational(T(c), T(d)))
    check cmp(l, m) == cmp(a * d, c * b) and cmp(x, y) == cmp(a * d, c * b), ctx
    same(l + m, fit(a * d + c * b, b * d), ctx)
    same(l - m, fit(a * d - c * b, b * d), ctx)
    same(l * m, fit(a * c, b * d), ctx)
    same(l + T(c), fit(a + c * b, b), ctx)
    same(x + y, reduced(a * d + c * b, b * d), ctx)
    same(x - y, reduced(a * d - c * b, b * d), ctx)
    same(x * y, reduced(a * c, b * d), ctx)
    same(x - T(c), reduced(a - c * b, b), ctx)
    if c != 0:
      same(l / m, (if c > 0: fit(a * d, b * c) else: fit(-a * d, -b * c)), ctx)
      same(x / y, reduced(a * d, b * c), ctx)
      same(x / T(c), reduced(a, b * c), ctx)
      same(l / T(c), (if c > 0: fit(a, b * c) else: fit(-a, -b * c)), ctx)

proc typeLimits() =
  let min = low(int) + 1
  check parts(initRational(min, M)) == (-1, 1) and parts(initRational(M, min)) == (-1, 1)
  check parts(initLazyRational(min, M)) == (min, M) and parts(initLazyRational(M, min)) == (min, M)
  check initLazyRational(min, M) == -1.toLazyRational
  template both(make: untyped) =
    check make(min, 2).floor == floorDiv(min, 2) and make(min, 2).ceil == ceilOf(min, 2)
    check parts(make(min, 2).abs) == (M, 2) and parts(-make(M, 2)) == (min, 2)
    check make(1, M).floor == 0 and make(1, M).ceil == 1 and make(-1, M).floor == -1 and make(-1, M).ceil == 0
    check make(M, 1).floor == M and make(min, 1).ceil == min
    check parts(make(M, 1).recip) == (1, M) and parts(make(min, 1).recip) == (-1, M)
    check make(min, 1) < make(M, 1) and make(min, M - 1) < make(min + 1, M)
    check defects(make(low(int), 1)) and defects(make(1, low(int)))
    ## 結果の分子が型の最小値になる和。
    check defects(make(min, 1) + make(-1, 1)) and defects(make(min, 1) - 1)
  both(initRational)
  both(initLazyRational)
  check defects(low(int).toRational) and defects(low(int).toLazyRational)
  check defects(checkedRational(low(int), 1)) and defects(checkedLazyRational(1, low(int)))
  check checkedRational(low(int), 0).isNone and checkedLazyRational(low(int), 0).isNone
  check parts(1.toRational + low(int)) == (min, 1) and defects(0.toRational + low(int)) and defects(0.toLazyRational + low(int))
  ## 範囲型はコンパイルできない。
  check not compiles(initRational(Natural(1), Natural(2))) and not compiles(initLazyRational(Natural(1), Natural(2)))
  check not compiles(checkedRational(Positive(1), Positive(2))) and not compiles(checkedLazyRational(Positive(1), Positive(2)))
  check not compiles(Natural(1).toRational) and not compiles(Natural(1).toLazyRational)
  check parts(initLazyRational(M - 1, M).reduce) == (M - 1, M)
  check parts(initLazyRational(M - 1, 2).reduce) == ((M - 1) div 2, 1)
  let cases = [((M - 1, M), (M - 2, M - 1)), ((M, M - 1), (M - 1, M - 2)), ((M - 1, M), (M - 1, M - 2)),
    ((M, 3), (M - 1, 3)), ((M div 2 + 1, M div 2), (M div 2, M div 2 - 1)), ((-(M - 1), M), (-(M - 2), M - 1)),
    ((-M, M - 1), (-(M - 1), M - 2)), ((1, M), (1, M - 1)), ((-1, M), (1, M)), ((M, 2), (M - 1, 3)),
    ((M div 7, 1), (M - 1, 7)), ((7, 7), (M div 7, M div 7)), ((-(M div 7), 1), (-(M - 1), 7)), ((M, 1), (-M, 1))]
  for (x, y) in cases:
    let ((a, b), (c, d)) = (x, y)
    let order = compare(mul(a, d), mul(c, b))
    compareAll(initRational(a, b), initRational(c, d), order, (a, b, c, d))
    compareAll(initLazyRational(a, b), initLazyRational(c, d), order, (a, b, c, d))
  check initRational(M - 1, M) > initRational(M - 2, M - 1)

proc intermediateValues() =
  check initRational(M, 2) * initRational(2, M) == one(Q) and initRational(M, 2) / initRational(M, 2) == one(Q)
  check initRational(M - 1, 3) * initRational(3, (M - 1) div 2) == 2.toRational
  check initRational(M, 6) * 6 == M.toRational and initRational(6, M) / 6 == initRational(1, M)
  let x = initRational(1, M - 1)
  check x + x == initRational(1, (M - 1) div 2) and x - x == zero(Q)
  check x + initRational(1, (M - 1) div 2) == initRational(3, M - 1)
  check initRational(M - 2, M - 1) + x == one(Q)
  let n = (M - 1) div 2
  check initRational(1, 2) + n == initRational(M, 2) and initRational(-1, 2) - n == initRational(-M, 2)
  ## 途中の値だけが `int` からあふれる和。
  check initRational(M, 2) + initRational(M, 2) == M.toRational
  check initRational(M, 2) - initRational(-M, 2) == M.toRational
  check initRational(M, 3) + initRational(-M, 3) == zero(Q)

proc overflows() =
  check defects(M.toRational * 2.toRational) and defects(initRational(1, M) * initRational(1, 2))
  check defects(initRational(M, 2) + initRational(M, 3)) and defects(initRational(1, 2) + M)
  check defects(M.toRational + 1) and defects(M.toRational * 2) and defects(initRational(1, M) / 2)
  check defects(initLazyRational(1, M) + initLazyRational(1, M))
  check defects(initLazyRational(1, M) - initLazyRational(1, M))
  check defects(initLazyRational(0, M) + initLazyRational(0, M))
  check defects(initLazyRational(M, 2) * initLazyRational(2, M))
  check defects(initLazyRational(1, 2) + M) and defects(initLazyRational(M, 1) * 2) and
    defects(initLazyRational(1, M) / 2)
  check defects(initRational(127'i8, 1) + 1'i8) and defects(initLazyRational(-127'i8, 1) - 1'i8)
  check defects(initRational(1'i32, high(int32)) * initRational(1'i32, 2))

proc structures() =
  proc laws[T](x: T) =
    let (a, m) = (Additive[T](), Multiplicative[T]())
    check identity(a) == zero(T) and identity(m) == one(T)
    check a.op(x, a.inv(x)) == zero(T) and a.op(x, identity(a)) == x and m.op(x, x.recip) == one(T)
    let none0: seq[T] = @[]
    check none0.iter.sum == zero(T) and none0.iter.product == one(T)
  laws(initRational(-3, 4))
  laws(initLazyRational(-6, 8))
  let q = [initRational(1, 2), initRational(1, 3), initRational(1, 6)]
  check q.iter.sum == one(Q) and q.iter.product == initRational(1, 36)
  check q.iter.max == some(q[0]) and q.iter.min == some(q[2])
  let l = [initLazyRational(1, 2), initLazyRational(1, 3), initLazyRational(1, 6)]
  check l.iter.sum == one(L) and parts(l.iter.product) == (1, 36)
  check binaryPowMul(initRational(2, 3), 5) == initRational(32, 243)

proc randomChains() =
  ## 約分せずに重ねた計算、毎回 `reduce` した計算、`Rational` の計算が一致する。
  var s = 0x0badc0de12345678'u64
  for k in 0 ..< 2_000:
    var (lazy, reduced, exact) = (zero(L), zero(L), zero(Q))
    for _ in 0 ..< 4:
      let (a, b) = (int(s.next mod 61) - 30, int(s.next mod 30) + 1)
      let op = s.next mod 4
      if op == 3 and a == 0: continue
      template step(x, y: untyped) =
        case op
        of 0: x += y
        of 1: x -= y
        of 2: x *= y
        else: x /= y
      step(lazy, initLazyRational(a, b))
      step(reduced, initLazyRational(a, b))
      step(exact, initRational(a, b))
      reduced = reduced.reduce
    check lazy.toRational == exact and reduced.toRational == exact and parts(reduced) == parts(exact), k

proc sorting() =
  const n = 200_000
  var s = 0x123456789abcdef1'u64
  template run(make: untyped; bound: uint64) =
    var values = newSeq[typeof(make(1, 1))](n)
    for v in values.mitems: v = make(int(s.next mod (2 * bound + 1)) - int(bound), int(s.next mod bound) + 1)
    let start = getMonoTime()
    values.sort
    let t = getMonoTime() - start
    echo typeof(values[0]), " ", t
    when defined(release): check t < timeLimit, t
    for i in 1 ..< n:
      let (x, y) = (parts(values[i - 1]), parts(values[i]))
      check compare(mul(x[0], y[1]), mul(y[0], x[1])) <= 0, (x, y)
  run(initRational, 1_000_000_000_000_000_000'u64)
  run(initLazyRational, 1_000_000_000'u64)

bigArithmetic()
construction()
zeroDenominator()
smallUnary()
smallBinary()
integerOperands()
assignOperandTypes()
randomWide()
randomNarrow(int8)
randomNarrow(int16)
randomNarrow(int32)
typeLimits()
intermediateValues()
overflows()
structures()
randomChains()
sorting()
if defined(release) and not defined(danger):
  let work = getTempDir() / "competition-rational-danger-" & $getCurrentProcessId()
  let (output, code) = execCmdEx(["nim", (when defined(cpp): "cpp" else: "c"),
    "-r -d:danger --opt:speed --multimethods:on --hints:off", "--path:" &
      quoteShell(currentSourcePath().parentDir.parentDir / "src"), "--nimcache:" & quoteShell(work / "cache"),
    "-o:" & quoteShell(work / "test"), quoteShell(currentSourcePath())].join(" "))
  removeDir(work)
  check code == 0, "-d:danger\n" & output
