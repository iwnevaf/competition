## `min`・`max` は標準のものをそのまま使う。Rust 版の契約のうち成り立つものと、違う点を確かめる。
import competition
import std/random

type Tagged = object
  key: int
  tag: char
proc `<`(a, b: Tagged): bool = a.key < b.key
proc `<=`(a, b: Tagged): bool = a.key <= b.key

proc bounds[T]() =
  let (lo, hi) = (low(T), high(T))
  doAssert min(lo, hi) == lo and min(hi, lo) == lo and max(lo, hi) == hi and max(hi, lo) == hi
  doAssert min(lo, lo) == lo and max(hi, hi) == hi

proc ties() =
  ## 標準の `max` は同値のとき左を返す。Rust 版と同じ右が要るなら `Max` の `op` を使う。
  let (a, b) = (Tagged(key: 0, tag: 'a'), Tagged(key: 0, tag: 'b'))
  doAssert min(a, b).tag == 'a' and max(a, b).tag == 'a'
  doAssert op(Min[Tagged](), a, b).tag == 'a' and op(Max[Tagged](), a, b).tag == 'b'

proc values() =
  doAssert min("b", "a") == "a" and max("b", "a") == "b"
  var rng = initRand(1)
  for _ in 0 ..< 10_000:
    let (a, b) = (rng.rand(-10 .. 10), rng.rand(-10 .. 10))
    doAssert min(a, b) == (if a < b: a else: b) and max(a, b) == (if a < b: b else: a), $(a, b)
    let (x, y) = (Tagged(key: a, tag: 'a'), Tagged(key: b, tag: 'b'))
    doAssert min(x, y).key == min(a, b) and max(x, y).key == max(a, b), $(a, b)

bounds[int8]()
bounds[int16]()
bounds[int32]()
bounds[int64]()
bounds[int]()
bounds[uint8]()
bounds[uint16]()
bounds[uint32]()
bounds[uint64]()
bounds[uint]()
ties()
values()
