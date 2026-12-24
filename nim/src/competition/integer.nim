import std/typetraits
import competition/lazy_iterator
from std/math import gcd
export math.gcd

template competitionDefineInteger(T: typedesc) =
  when T is SomeUnsignedInt:
    proc gcd*(a, b: T): T {.inline.} =
      ## `a` と `b` の最大公約数を返す。`gcd(a, 0)` は `a`、`gcd(0, 0)` は 0。`O(log max(a, b))`。
      math.gcd(a, b)

  proc lcm*(a, b: T): T =
    ## `a` と `b` の最小公倍数（0 以上）を返す。どちらかが 0 なら 0。
    ##
    ## 符号付き整数の最小値は渡さない。結果が型に収まれば途中もあふれず、収まらない符号付き整数では `Defect`。計算量は `gcd` と同じ。
    if a == 0 or b == 0: return 0
    let q = a div gcd(a, b)
    when T is SomeSignedInt: abs(q) * abs(b)
    else: q * b

  proc floorDiv*(a, b: T): T {.inline.} =
    ## `a / b` を切り捨てた値 `⌊a / b⌋` を返す。負の数でも、負の無限大の方向へ丸める。
    ##
    ## `b` が 0 のときと、符号付き整数の最小値を -1 で割ったときは `Defect`。`O(1)`。
    ##
    ## ```nim
    ## doAssert floorDiv(-7, 2) == -4 # -7 div 2 は -3
    ## ```
    doAssert b != 0, "0 では割れない"
    when T is SomeSignedInt:
      if b == -1 and a == low(T): raise newException(OverflowDefect, "商が型に収まらない")
    let (q, r) = (a div b, a mod b)
    if r != 0 and (r < 0) != (b < 0): q - 1 else: q

  proc ceilDiv*(a, b: T): T {.inline.} =
    ## `a / b` を切り上げた値 `⌈a / b⌉` を返す。負の数でも、正の無限大の方向へ丸める。
    ##
    ## `b` が 0 のときと、符号付き整数の最小値を -1 で割ったときは `Defect`。`O(1)`。
    ##
    ## ```nim
    ## doAssert ceilDiv(7, 2) == 4
    ## ```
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
  ## `values` の全要素の最大公約数（0 以上）を返す。空なら 0。`[12, 18, 8].gcdAll` は 2。
  ##
  ## `values` は、`seq`・配列・遅延イテレータなどの整数の列。符号付き整数の最小値は渡さない。
  ## `Natural` などの範囲型は、元の整数型で返す。要素数を `n` として `O(n + log max)`。
  mixin iter
  competitionGcdAll(values.iter)

proc lcmAll*[C](values: C): auto {.inline.} =
  ## `values` の全要素の最小公倍数（0 以上）を返す。空なら 1、0 を含めば 0。`[4, 6, 10].lcmAll` は 60。
  ##
  ## `values` は、`seq`・配列・遅延イテレータなどの整数の列。符号付き整数の最小値は渡さない。
  ## 先頭からの途中の最小公倍数も、型に収まる必要がある。`Natural` などの範囲型は、元の整数型で返す。
  ## 要素数を `n` として、`lcm` を `n` 回呼ぶ時間がかかる。
  mixin iter
  competitionLcmAll(values.iter)
