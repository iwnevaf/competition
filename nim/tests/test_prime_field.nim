import competition
import std/[algorithm, hashes, math, os, osproc, strutils, tables]

const
  seed = 0x2545f4914f6cdd1d'u64
  randomCases = 100_000

template check(cond: bool; context: untyped) =
  if not cond: raise newException(AssertionDefect, astToStr(cond) & " " & $context)

template check(cond: bool) = check(cond, "")

template defects(body: untyped): bool =
  try:
    when typeof(body) is void: body
    else: discard body
    false
  except Defect: true

proc next(s: var uint64): uint64 =
  s = s xor s shl 13
  s = s xor s shr 7
  s = s xor s shl 17
  s

proc naiveMod(x, p: int): int = floorMod(x, p)

proc checkPair[P: static int](F: typedesc[Fp[P]]; x, y: int; label = "") =
  let (a, b) = (F.init(x), F.init(y))
  template ctx: untyped = "P = " & $P & ", " & label & "x = " & $x & ", y = " & $y
  check (a + b).value == naiveMod(x + y, P), ctx
  check (a - b).value == naiveMod(x - y, P), ctx
  check (a * b).value == naiveMod(x * y, P), ctx
  check (-a).value == naiveMod(-x, P), ctx
  check cmp(a, b) == cmp(x, y), ctx
  check (a < b) == (x < y) and (a <= b) == (x <= y) and (a > b) == (x > y), ctx
  check (a == b) == (x == y), ctx
  var c = a
  c += b
  check c == a + b, ctx
  c = a
  c -= b
  check c == a - b, ctx
  c = a
  c *= b
  check c == a * b, ctx
  if y != 0:
    check a / b * b == a, ctx
    c = a
    c /= b
    check c == a / b, ctx

proc checkInverse[P: static int](F: typedesc[Fp[P]]; x: int; label = "") =
  let a = F.init(x)
  template ctx: untyped = "P = " & $P & ", " & label & "x = " & $x
  if x == 0:
    check a.checkedInv.isNone, ctx
    return
  let r = a.inv
  check a * r == one(F), ctx
  check r.value in 0 ..< P, ctx
  check a.invFermat == r and a.checkedInv == some(r), ctx

proc checkIntegerOps[P: static int](F: typedesc[Fp[P]]; x, i: int; label = "") =
  let (a, b) = (F.init(x), F.init(i))
  template ctx: untyped = "P = " & $P & ", " & label & "x = " & $x & ", i = " & $i
  check a + i == a + b and i + a == b + a, ctx
  check a - i == a - b and i - a == b - a, ctx
  check a * i == a * b and i * a == b * a, ctx
  var c = a
  c += i
  check c == a + b, ctx
  c -= i
  check c == a, ctx
  c *= i
  check c == a * b, ctx
  if b != zero(F):
    check a / i == a / b, ctx
    c = a
    c /= i
    check c == a / b, ctx
  if a != zero(F): check i / a == b / a, ctx

proc exhaustive[P: static int](F: typedesc[Fp[P]]) =
  for x in 0 ..< P:
    F.checkInverse(x)
    for y in 0 ..< P: F.checkPair(x, y)
    for i in -2 * P .. 2 * P: F.checkIntegerOps(x, i)
    for i in [low(int), low(int) + 1, high(int) - 1, high(int)]: F.checkIntegerOps(x, i)

proc fixedLarge[P: static int](F: typedesc[Fp[P]]) =
  var d: F
  check F.modulus == P and d == zero(F) and zero(F).value == 0 and one(F).value == 1
  check (zero(F) - one(F)).value == P - 1 and -zero(F) == zero(F)
  let last = F.init(P - 1)
  check (last + last).value == P - 2 and last * last == one(F) and last.inv == last
  let values = [0, 1, 2, P div 2, P - 2, P - 1]
  for x in values:
    F.checkInverse(x)
    for y in values: F.checkPair(x, y)
    for i in [0, P, -P, P - 1, -1, low(int), low(int) + 1, high(int) - 1, high(int)]: F.checkIntegerOps(x, i)
  check $last == $(P - 1)
  check hash(F.init(-1)) == hash(last) and {last: 5}.toTable[F.init(-1)] == 5
  check [last, one(F), zero(F)].sorted == @[zero(F), one(F), last]

proc extremes[P: static int](F: typedesc[Fp[P]]) =
  template signed(T: typedesc) =
    for v in [low(T), low(T) + 1, T(-1), T(0), T(1), high(T) - 1, high(T)]:
      check F.init(v).value == naiveMod(int(v), P), $P & " " & $T & " " & $v
  template unsigned(T: typedesc) =
    for v in [T(0), T(1), high(T) - 1, high(T)]:
      check F.init(v).value == int(uint64(v) mod uint64(P)), $P & " " & $T & " " & $v
  signed(int8)
  signed(int16)
  signed(int32)
  signed(int64)
  signed(int)
  unsigned(uint8)
  unsigned(uint16)
  unsigned(uint32)
  unsigned(uint64)
  unsigned(uint)

proc random[P: static int](F: typedesc[Fp[P]]) =
  var state = seed
  for k in 0 ..< randomCases:
    let x = int(state.next mod uint64(P))
    let y = int(state.next mod uint64(P))
    let i = cast[int](state.next)
    let label = "seed = " & $seed & ", case = " & $k & ", "
    F.checkPair(x, y, label)
    F.checkInverse(x, label)
    F.checkIntegerOps(x, i, label)
    check F.init(i).value == naiveMod(i, P), label & $i
    let u = state.next
    check F.init(u).value == int(u mod uint64(P)), label & $u

proc sumAndProduct[P: static int](F: typedesc[Fp[P]]) =
  let none0: seq[F] = @[]
  check none0.iter.sum == zero(F) and none0.iter.product == one(F)
  let values = (1 .. 20).iter.map(v => F.init(P - v)).collect
  var (s, p) = (0, 1)
  for x in values:
    s = (s + x.value) mod P
    p = p * x.value mod P
  check values.iter.sum.value == s and values.iter.product.value == p

proc powers[P: static int](F: typedesc[Fp[P]]) =
  var state = seed
  check binaryPowMul(zero(F), 0) == one(F)
  for k in 0 ..< 1000:
    let base = F.init(state.next)
    template ctx(e: untyped): untyped = "P = " & $P & ", case = " & $k & ", base = " & $base & ", e = " & $e
    var naive = one(F)
    var table = initBinaryPowerMul(base)
    for e in 0 ..< 40:
      check binaryPowMul(base, e) == naive and table.pow(e) == naive, ctx(e)
      naive *= base
    let e = int(state.next shr 1)
    check table.pow(e) == binaryPowMul(base, e), ctx(e)
    if base != zero(F): check binaryPowMul(base, P - 1) == one(F), ctx(P - 1)

proc additiveGroup[P: static int](F: typedesc[Fp[P]]) =
  let m = Additive[F]()
  static: doAssert isCommutative(Additive[F]) and m is Group
  for x in [0, 1, 2, P div 2, P - 2, P - 1]:
    let a = F.init(x)
    check identity(m) == zero(F) and m.op(a, identity(m)) == a and m.op(identity(m), a) == a, (P, x)
    check m.op(a, m.inv(a)) == zero(F) and m.op(m.inv(a), a) == zero(F), (P, x)
    let p = Multiplicative[F]()
    check p.op(a, identity(p)) == a, (P, x)
    if a != zero(F): check p.op(a, a.inv) == identity(p), (P, x)

proc parsing() =
  type M = Fp[998244353]
  for (s, v) in {"0": 0, "998244352": 998244352, "998244353": 0, "-1": 998244352, "+5": 5, "-998244353": 0,
      "-0": 0, "+0": 0, "000012": 12}:
    check M.parse(s).value == v, s
  check Fp[2].parse("1").value == 1 and Fp[2].parse("-1").value == 1
  check Fp[2147483647].parse("-2147483647").value == 0
  for s in ["", "-", "+", "1a", " 1", "1.0", "1 ", "--1", "+-1", "a", "１"]:
    var failed = false
    try: discard M.parse(s)
    except ValueError: failed = true
    check failed, s
  var state = seed
  for k in 0 ..< 10_000:
    let v = cast[int](state.next) shr (state.next mod 64)
    check M.parse($v).value == naiveMod(v, 998244353), $v
    check Fp[7].parse($v).value == naiveMod(v, 7), $v
    var digits = ""
    let negative = state.next mod 2 == 0
    for _ in 0 .. int(state.next mod 100): digits.add char(ord('0') + int(state.next mod 10))
    var rest = 0
    for c in digits: rest = (rest * 10 + ord(c) - ord('0')) mod 998244353
    check M.parse((if negative: "-" else: "") & digits).value == naiveMod(if negative: -rest else: rest, 998244353), digits

proc zeroHasNoInverse() =
  type M = Fp[998244353]
  let (o, z) = (one(M), zero(M))
  check defects(z.inv)
  check defects(z.invFermat)
  check defects(o / z)
  check defects(o / 0)
  check defects(o / 998244353)
  check defects(o / -998244353)
  check defects(1 / z)
  var x = o
  check defects(x /= z)
  check defects(x /= 0)

proc rejectedModuli() =
  static:
    doAssert compiles(Fp[2].init(0)) and compiles(zero(Fp[2147483647]))
    doAssert not compiles(Fp[1].init(0))
    doAssert not compiles(zero(Fp[4]))
    doAssert not compiles(one(Fp[1000000000]))
    doAssert not compiles(Fp[2147483648].init(0))
    doAssert not compiles(Fp[2147483659].init(0))
    doAssert not compiles(Fp[0].modulus)
    doAssert not compiles(Fp[-7].init(0))
    doAssert not compiles(Fp[2147117569].init(0))
  let dir = getTempDir() / "competition-prime-field-" & $getCurrentProcessId()
  createDir(dir)
  defer: removeDir(dir)
  for p in ["998244353", "0", "1", "4", "1000000000", "2147483648", "2147483659"]:
    let file = dir / "modulus" & p & ".nim"
    writeFile(file, "import competition\nvar x: Fp[" & p & "]\ndiscard x\n")
    let (output, code) = execCmdEx("nim check --hints:off --path:" &
      quoteShell(currentSourcePath().parentDir.parentDir / "src") & " " & quoteShell(file))
    if p == "998244353": check code == 0, output
    else: check code != 0 and "Fp の法は 2^31 未満の素数にする" in output, p & "\n" & output

exhaustive(Fp[2])
exhaustive(Fp[3])
exhaustive(Fp[5])
exhaustive(Fp[7])
exhaustive(Fp[13])
template large(run: untyped) =
  run(Fp[2147483647])
  run(Fp[1000000007])
  run(Fp[998244353])
large fixedLarge
large extremes
extremes(Fp[2])
large random
large sumAndProduct
sumAndProduct(Fp[2])
large additiveGroup
additiveGroup(Fp[2])
large powers
powers(Fp[2])
powers(Fp[13])
parsing()
proc assignOperandTypes() =
  ## 複合代入は、二項演算と同じ型の整数を受ける。
  proc check[I](F: typedesc; n: I) =
    var x = F.init(5)
    let steps = (x + n, (x + n) - n, ((x + n) - n) * n, (((x + n) - n) * n) / n)
    x += n
    doAssert x == steps[0], $I
    x -= n
    doAssert x == steps[1], $I
    x *= n
    doAssert x == steps[2], $I
    x /= n
    doAssert x == steps[3], $I
  type F = Fp[998244353]
  check(F, 3)
  check(F, 3'i8)
  check(F, 3'i16)
  check(F, 3'i32)
  check(F, 3'i64)
  check(F, Natural(3))
  check(F, F.init(3))
  var x = F.init(1)
  let (big, text) = (3'u64, "3")
  doAssert compiles(x + big) == compiles(x += big) and not compiles(x += text)

zeroHasNoInverse()
assignOperandTypes()
rejectedModuli()
