import competition
import std/random

proc commutative[M](m: M): bool =
  mixin isCommutative
  isCommutative(M)

proc checkMonoid[M, V](m: M; values: seq[V]; context: string) =
  mixin identity, op
  ## 結合則と左右単位元を、`values` のすべての三つ組で確かめる。
  let e = identity(m)
  for a in values:
    doAssert op(m, e, a) == a and op(m, a, e) == a, context & ": 単位元 " & $a
    for b in values:
      for c in values:
        doAssert op(m, op(m, a, b), c) == op(m, a, op(m, b, c)), context & ": 結合則 " & $(a, b, c)

proc checkCommutative[M, V](m: M; values: seq[V]; context: string) =
  doAssert commutative(m)
  checkMonoid(m, values, context)
  for a in values:
    for b in values: doAssert op(m, a, b) == op(m, b, a), context & ": 可換性 " & $(a, b)

proc checkGroup[M, V](m: M; values: seq[V]; context: string) =
  mixin inv
  checkCommutative(m, values, context)
  for a in values:
    doAssert op(m, a, inv(m, a)) == identity(m) and op(m, inv(m, a), a) == identity(m),
      context & ": 逆元 " & $a

proc checkInteger[T](name: string) =
  let bound = high(T) div 4
  proc additive(values: seq[T]; context: string) =
    when T is SomeSignedInt: checkGroup(Additive[T](), values, context)
    else:
      checkCommutative(Additive[T](), values, context)
      doAssert not compiles(inv(Additive[T](), T(1)))
  doAssert zero(T) == T(0) and one(T) == T(1)
  doAssert identity(Additive[T]()) == T(0) and identity(Min[T]()) == high(T) and identity(Max[T]()) == low(T)
  var fixed = @[T(0), T(1), T(2), bound]
  when T is SomeSignedInt: fixed.add [T(-1), T(-2), -bound]
  additive(fixed, name)
  let extremes = @[low(T), low(T) + 1, T(0), T(1), high(T) - 1, high(T)]
  checkCommutative(Min[T](), extremes, name)
  checkCommutative(Max[T](), extremes, name)
  for v in extremes: doAssert op(Min[T](), v, v) == v and op(Max[T](), v, v) == v
  for seed in 1 .. 20:
    var rng = initRand(seed)
    let context = name & " seed = " & $seed
    var values: seq[T]
    for _ in 0 ..< 12: values.add rng.rand((when T is SomeSignedInt: -bound else: T(0)) .. bound)
    additive(values, context)
    values = @[low(T), high(T)]
    for _ in 0 ..< 12: values.add cast[T](rng.next)
    checkCommutative(Min[T](), values, context)
    checkCommutative(Max[T](), values, context)
    doAssert values.iter.fold(identity(Min[T]()), (x, y) => op(Min[T](), x, y)) == min(values), context
    doAssert values.iter.fold(identity(Max[T]()), (x, y) => op(Max[T](), x, y)) == max(values), context

type
  Tagged = object
    key: int
    tag: char
  Compose = object
  Residue = object
    v: int
  Xor = object

proc `<`(a, b: Tagged): bool = a.key < b.key
proc low(t: typedesc[Tagged]): Tagged = Tagged(key: 0, tag: '-')
proc high(t: typedesc[Tagged]): Tagged = Tagged(key: 255, tag: '+')

proc identity(m: Compose): (int, int) = (1, 0)
proc op(m: Compose; f, g: (int, int)): (int, int) = (f[0] * g[0] mod 97, (g[0] * f[1] + g[1]) mod 97)

proc `+`(a, b: Residue): Residue = Residue(v: (a.v + b.v) mod 7)
proc `-`(a: Residue): Residue = Residue(v: (7 - a.v) mod 7)
proc zero(t: typedesc[Residue]): Residue = Residue(v: 0)

proc identity(m: Xor): int = 0
proc op(m: Xor; a, b: int): int = a xor b
proc inv(m: Xor; a: int): int = a
template isCommutative(M: typedesc[Xor]): bool = true

proc ties() =
  let (a, b) = (Tagged(key: 5, tag: 'l'), Tagged(key: 5, tag: 'r'))
  doAssert op(Min[Tagged](), a, b) == a and op(Max[Tagged](), a, b) == b
  doAssert identity(Min[Tagged]()).tag == '+' and identity(Max[Tagged]()).tag == '-'
  doAssert op(Min[string](), "b", "a") == "a" and op(Max[string](), "b", "a") == "b"

proc ownMonoids() =
  var rng = initRand(1)
  var values: seq[(int, int)]
  for _ in 0 ..< 10: values.add (rng.rand(96), rng.rand(96))
  checkMonoid(Compose(), values, "Compose")
  doAssert not commutative(Compose()) and not commutative(Multiplicative[int]())
  var differs = false
  for f in values:
    for g in values:
      let x = rng.rand(96)
      let h = op(Compose(), f, g)
      doAssert (h[0] * x + h[1]) mod 97 == (g[0] * ((f[0] * x + f[1]) mod 97) + g[1]) mod 97, $(f, g, x)
      if h != op(Compose(), g, f): differs = true
  doAssert differs
  var residues: seq[Residue]
  for v in 0 ..< 7: residues.add Residue(v: v)
  checkGroup(Additive[Residue](), residues, "Residue")
  checkGroup(Xor(), @[0, 1, 5, -3, high(int), low(int)], "Xor")

proc powers() =
  doAssert binaryPow(7, 5, Additive[int]()) == 35 and binaryPow(7, 0, Additive[int]()) == 0
  doAssert binaryPow(7, 9, Min[int]()) == 7 and binaryPow(7, 0, Min[int]()) == high(int)
  doAssert binaryPow(-7, 3, Max[int]()) == -7 and binaryPow(-7, 0, Max[int]()) == low(int)

checkInteger[int8]("int8")
checkInteger[int16]("int16")
checkInteger[int32]("int32")
checkInteger[int64]("int64")
checkInteger[int]("int")
checkInteger[uint8]("uint8")
checkInteger[uint16]("uint16")
checkInteger[uint32]("uint32")
checkInteger[uint64]("uint64")
checkInteger[uint]("uint")
ties()
ownMonoids()
powers()
