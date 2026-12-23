import competition
import std/random

type Aff = object
proc identity(m: Aff): (int, int) = (1, 0)
proc op(m: Aff; f, g: (int, int)): (int, int) = (f[0] * g[0] mod 97, (g[0] * f[1] + g[1]) mod 97)

type Mod[T] = object
  modulus: T
proc identity[T](m: Mod[T]): T = T(1)
proc op[T](m: Mod[T]; a, b: T): T = a * b mod m.modulus

type Table2 = object
  size: int
proc identity(m: Table2): seq[int] =
  for i in 0 ..< m.size * m.size: result.add ord(i div m.size == i mod m.size)
proc op(m: Table2; a, b: seq[int]): seq[int] =
  result = newSeq[int](a.len)
  for i in 0 ..< m.size:
    for j in 0 ..< m.size:
      for k in 0 ..< m.size: result[i * m.size + j] += a[i * m.size + k] * b[k * m.size + j]

proc isMonoid[M](m: M): bool = M is Monoid
proc isGroup[M](m: M): bool = M is Group

proc checkLaws[T](bound: int64) =
  ## 3 つの積が範囲に収まる値で、結合則と左右単位元を確かめる。
  let m = Multiplicative[T]()
  doAssert one(T) == T(1) and identity(m) == T(1)
  for value in [low(T), T(0), T(1), high(T)]:
    doAssert op(m, identity(m), value) == value and op(m, value, identity(m)) == value
  var rng = initRand(bound + 1)
  proc sample(): T =
    let magnitude = rng.rand(0'i64 .. bound)
    when T is SomeSignedInt: (if rng.rand(1) == 1: T(-magnitude) else: T(magnitude))
    else: T(magnitude)
  for _ in 0 ..< 1000:
    let (a, b, c) = (sample(), sample(), sample())
    doAssert op(m, op(m, a, b), c) == op(m, a, op(m, b, c)), $(a, b, c)
    doAssert op(m, identity(m), a) == a and op(m, a, identity(m)) == a, $a

proc laws() =
  checkLaws[int8](5)
  checkLaws[int16](31)
  checkLaws[int32](1290)
  checkLaws[int64](2097151)
  checkLaws[int](2097151)
  checkLaws[uint8](6)
  checkLaws[uint16](40)
  checkLaws[uint32](1625)
  checkLaws[uint64](2642245)
  checkLaws[uint](2642245)

proc concepts() =
  doAssert isMonoid(Multiplicative[int]()) and isMonoid(Additive[uint8]()) and isMonoid(Min[int]())
  doAssert isMonoid(Aff()) and isMonoid(Mod[int32](modulus: 7)) and isMonoid(Table2(size: 2))
  doAssert not isMonoid(5) and not isMonoid("")
  doAssert isGroup(Additive[int]()) and not isGroup(Additive[uint]())
  doAssert not isGroup(Multiplicative[int]()) and not isGroup(Aff()) and not isGroup(Max[int]())
  doAssert Value(Aff) is (int, int) and Value(Mod[int32]) is int32 and Value(Table2) is seq[int]
  doAssert Value(Multiplicative[uint8]) is uint8 and Value(Min[int64]) is int64

laws()
concepts()
