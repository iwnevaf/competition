include direct_call
type F2[I, E, T, J; ID: static int] = object
  it: I
  f: Fn[E, T, J, ID]
  cur: J
  has: bool
proc next[T](s: var ViewIter[T], o: var T): bool {.inline.} =
  if s.n > 0: (o = s.p[0]; s.p = cast[ptr UncheckedArray[T]](addr s.p[1]); dec s.n; result = true)
proc next(s: var RangeIter, o: var int): bool {.inline.} =
  if s.i < s.e: (o = s.i; inc s.i; result = true)
proc next[I, E, T, U; ID: static int](s: var MapIter[I, E, T, U, ID], o: var U): bool {.inline.} =
  mixin next
  var x {.noinit.}: T
  if s.it.next(x): (o = s.f.call(x); result = true)
proc next[I, E, T; ID: static int](s: var FilterIter[I, E, T, ID], o: var T): bool {.inline.} =
  mixin next
  while s.it.next(o):
    if s.f.call(o): return true
proc next[I, E, T, J, U; ID: static int](s: var F2[I, E, T, J, ID], o: var U): bool {.inline.} =
  mixin next
  while true:
    if s.has:
      if s.cur.next(o): return true
      s.has = false
    var x: T
    if not s.it.next(x): return false
    s.cur = s.f.call(x); s.has = true
proc flat2[I, E, T, J; ID: static int](it: I, f: Fn[E, T, J, ID]): F2[I, E, T, J, ID] = F2[I, E, T, J, ID](it: it, f: f)
proc psum[I](it: I): int {.inline.} =
  var it = it
  var x: int
  while it.next(x): result += x
import std/[monotimes, times, os, strutils]
template bench(name: string, body: untyped) =
  var best = high(int64); var r = 0
  for _ in 0..<3:
    let t = getMonoTime()
    r = body
    best = min(best, (getMonoTime() - t).inMilliseconds)
  stdout.write name, " ", best, "ms|"
  if r == 1: echo r
proc main =
  let k = 3 + paramCount()
  let n = 100_000_000
  var a = newSeq[int](1_000_000)
  for i in 0..<a.len: a[i] = i xor k
  bench "range items": (0..<n).iter.map(x => x xor k).filter(x => x mod 3 == 0).sum
  bench "range pull": (0..<n).iter.map(x => x xor k).filter(x => x mod 3 == 0).psum
  bench "seq items":
    var s = 0
    for t in 0..<100: s += a.iter.map(x => x xor t).sum
    s
  bench "seq pull":
    var s = 0
    for t in 0..<100: s += a.iter.map(x => x xor t).psum
    s
  bench "short items":
    var s = 0
    for i in 0..<10_000_000: s += (0..<3).iter.map(j => i xor j).sum
    s
  bench "short pull":
    var s = 0
    for i in 0..<10_000_000: s += (0..<3).iter.map(j => i xor j).psum
    s
  bench "flat items": (0..<10_000_000).iter.flatMap(i => (0..<5).iter.map(j => i xor j)).sum
  let q = (0..<10_000_000).iter
  bench "flat pull": flat2(q, lam(int, i => (0..<5).iter.map(j => i xor j))).psum
  echo ""
main()
