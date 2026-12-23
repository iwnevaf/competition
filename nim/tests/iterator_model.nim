import competition
import std/random

type
  Big* = tuple[a, b, c, d, e: int]
  Model* = object
    items*: seq[seq[int]]

proc seqOf*(r: var Rand; most, high: int): seq[int] =
  for _ in 0 ..< r.rand(most): result.add r.rand(high)

proc bigOf*(x: int): Big = (x, x + 1, x + 2, x + 3, x + 4)

template agree*(it: untyped; expected: untyped) =
  let want = expected
  doAssert it.collect == want
  doAssert it.count == want.len
  doAssert it.last == (if want.len > 0: some(want[^1]) else: none(typeof(want[0])))
  var c = it
  for i in 0 ..< want.len:
    doAssert c.next == some(want[i])
    if (i and 3) == 1:
      let d = c
      doAssert d.collect == want[i + 1 .. ^1]
      c = d
  doAssert c.next.isNone
  var looped: typeof(want)
  for x in it: looped.add x
  doAssert looped == want

template runRandom*(body: untyped) =
  ## `r` を乱数として `body` を繰り返す。失敗したシードを表示する。
  for i in 0 ..< 10000:
    var r {.inject.} = initRand(149 + i)
    try: body
    except Defect, CatchableError:
      echo "失敗したシード: ", 149 + i
      raise
  echo "ok"
