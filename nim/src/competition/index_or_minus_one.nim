import std/options
import std/typetraits

template competitionSigned(T: typedesc[SomeInteger]): typedesc =
  when T is uint8: int8
  elif T is uint16: int16
  elif T is uint32: int32
  elif T is uint64: int64
  elif T is uint: int
  else: T

proc orMinusOne*[T: SomeInteger | system.range](value: Option[T]): auto =
  ## 値 `i` があれば `i`、なければ `-1` を返す。整数の `Option` に使える。`O(1)`。
  ##
  ## 符号なし整数は、同じ幅の符号付き整数にして返す。収まらない値なら `Defect`。`Natural` などの範囲型は、元の整数型で返す。
  ##
  ## ```nim
  ## let a = @[1, 3, 5]
  ## doAssert a.iter.position(x => x >= 4).orMinusOne == 2
  ## doAssert a.iter.position(x => x >= 6).orMinusOne == -1
  ## ```
  when T is system.range:
    type B = rangeBase(T)
    when B isnot SomeInteger: {.error: "orMinusOne は整数の Option だけに使える".}
    (if value.isSome: some(B(value.get)) else: none(B)).orMinusOne
  else:
    type S = competitionSigned(T)
    if value.isNone: return S(-1)
    let x = value.get
    when T is SomeUnsignedInt:
      if x > T(high(S)): raise newException(AssertionDefect, $x & " は " & $S & " に収まらない")
    S(x)
