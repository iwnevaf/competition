import std/typetraits
import competition/lazy_iterator
from std/math import gcd
export math.gcd

template competitionDefineInteger(T: typedesc) =
  when T is SomeUnsignedInt:
    proc gcd*(a, b: T): T {.inline.} =
      ## `math.gcd` と同じ。標準のものは、`gcd(x, 2)` のように符号なし整数と整数リテラルを渡すとコンパイルできない。
      math.gcd(a, b)

  proc lcm*(a, b: T): T =
    ## 非負の最小公倍数。片方が 0 なら 0。符号付きの最小値は対象外。結果が収まらない符号付き整数では `Defect`。
    if a == 0 or b == 0: return 0
    let q = a div gcd(a, b)
    when T is SomeSignedInt: abs(q) * abs(b)
    else: q * b

  proc floorDiv*(a, b: T): T {.inline.} =
    ## `a / b` を負の無限大方向に丸める。0 除算と、符号付きの最小値 / -1 は `Defect`。
    doAssert b != 0, "0 では割れない"
    when T is SomeSignedInt:
      if b == -1 and a == low(T): raise newException(OverflowDefect, "商が型に収まらない")
    let (q, r) = (a div b, a mod b)
    if r != 0 and (r < 0) != (b < 0): q - 1 else: q

  proc ceilDiv*(a, b: T): T {.inline.} =
    ## `a / b` を正の無限大方向に丸める。0 除算と、符号付きの最小値 / -1 は `Defect`。
    doAssert b != 0, "0 では割れない"
    when T is SomeSignedInt:
      if b == -1 and a == low(T): raise newException(OverflowDefect, "商が型に収まらない")
    let (q, r) = (a div b, a mod b)
    if r != 0 and (r < 0) == (b < 0): q + 1 else: q

competitionDefineInteger(int)
competitionDefineInteger(int8)
competitionDefineInteger(int16)
competitionDefineInteger(int32)
competitionDefineInteger(int64)
competitionDefineInteger(uint)
competitionDefineInteger(uint8)
competitionDefineInteger(uint16)
competitionDefineInteger(uint32)
competitionDefineInteger(uint64)

proc lcm*[T: system.range](a, b: T): auto {.inline.} =
  ## `Natural` などの範囲型を元の整数型として扱う `lcm`。
  lcm(rangeBase(T)(a), rangeBase(T)(b))

proc floorDiv*[T: system.range](a, b: T): auto {.inline.} =
  ## `Natural` などの範囲型を元の整数型として扱う `floorDiv`。
  floorDiv(rangeBase(T)(a), rangeBase(T)(b))

proc ceilDiv*[T: system.range](a, b: T): auto {.inline.} =
  ## `Natural` などの範囲型を元の整数型として扱う `ceilDiv`。
  ceilDiv(rangeBase(T)(a), rangeBase(T)(b))

proc competitionGcdAll[I](it: I): auto {.inline.} =
  ## `gcdAll` の本体。累積値で割り切れる要素では `gcd` を呼ばないので、`gcd` の反復は全体で O(log max)。
  mixin iterEach
  type Item = IterItem(I)
  when Item is system.range:
    type T = rangeBase(Item)
  else:
    type T = Item
  var total = T(0)
  for item in it.iterEach:
    let x = T(item)
    if total == 0: total = gcd(total, x)
    else:
      let rest = (when T is SomeSignedInt: abs(x) else: x) mod total
      if rest != 0: total = gcd(total, rest)
  total

proc competitionLcmAll[I](it: I): auto {.inline.} =
  ## `lcmAll` の本体。
  mixin iterEach
  type Item = IterItem(I)
  when Item is system.range:
    type T = rangeBase(Item)
  else:
    type T = Item
  var total = T(1)
  for x in it.iterEach: total = lcm(total, T(x))
  total

proc gcdAll*[C](values: C): auto {.inline.} =
  ## 全要素の最大公約数。空なら 0。`values` は `iter` を呼べる整数の列。符号付きの最小値は対象外。
  ## `Natural` などの範囲型は元の整数型で返す。要素数を `n` とすると O(n + log max) 時間。
  mixin iter
  competitionGcdAll(values.iter)

proc lcmAll*[C](values: C): auto {.inline.} =
  ## 先頭から順に求めた全要素の最小公倍数。空なら 1、0 を含めば 0。`values` は `iter` を呼べる整数の列。
  ##
  ## `Natural` などの範囲型は元の整数型で返す。符号付きの最小値は対象外。途中の最小公倍数も型に収まる必要がある。
  mixin iter
  competitionLcmAll(values.iter)
