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
  ## 値があればその値、なければ `-1` を返す。
  ## 符号なし整数は同じ幅の符号付き整数にして返し、収まらない値は `Defect`。`Natural` などの範囲型は元の整数型として扱う。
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
