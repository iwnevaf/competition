# 方式: opt=Option pull, out=bool+out引数 pull, push=inline iterator items
head='''
import std/[options, sugar, monotimes, times, os, strutils]
type
  SeqIter[T] = object
    p: ptr UncheckedArray[T]
    i, n: int
  RangeIter = object
    i, e: int
  MapIter[I, T, U] = object
    it: I
    f: proc(x: T): U {.closure.}
  FilterIter[I, T] = object
    it: I
    f: proc(x: T): bool {.closure.}
  FlatIter[I, T, J] = object
    it: I
    f: proc(x: T): J {.closure.}
    cur: J
    has: bool
'''
opt='''
proc next[T](s: var SeqIter[T]): Option[T] {.inline.} =
  if s.i < s.n: (result = some(s.p[s.i]); inc s.i)
proc next(s: var RangeIter): Option[int] {.inline.} =
  if s.i < s.e: (result = some(s.i); inc s.i)
proc next[I, T, U](s: var MapIter[I, T, U]): Option[U] {.inline.} =
  let x = s.it.next()
  if x.isSome: result = some(s.f(x.unsafeGet))
proc next[I, T](s: var FilterIter[I, T]): Option[T] {.inline.} =
  while true:
    let x = s.it.next()
    if x.isNone or s.f(x.unsafeGet): return x
proc next[I, T, J](s: var FlatIter[I, T, J]): auto {.inline.} =
  while true:
    if s.has:
      let y = s.cur.next()
      if y.isSome: return y
      s.has = false
    let x = s.it.next()
    if x.isNone: return typeof(s.cur.next()).default
    s.cur = s.f(x.unsafeGet); s.has = true
template itemOf(it: typed): typedesc = typeof((var t = it; t.next().get))
proc sum[I](it: sink I): int {.inline.} =
  var it = it
  while true:
    let x = it.next()
    if x.isNone: break
    result += x.unsafeGet
'''
out='''
proc next[T](s: var SeqIter[T], o: var T): bool {.inline.} =
  if s.i < s.n: (o = s.p[s.i]; inc s.i; result = true)
proc next(s: var RangeIter, o: var int): bool {.inline.} =
  if s.i < s.e: (o = s.i; inc s.i; result = true)
proc next[I, T, U](s: var MapIter[I, T, U], o: var U): bool {.inline.} =
  var x: T
  if s.it.next(x): (o = s.f(x); result = true)
proc next[I, T](s: var FilterIter[I, T], o: var T): bool {.inline.} =
  while s.it.next(o):
    if s.f(o): return true
proc next[I, T, J, U](s: var FlatIter[I, T, J], o: var U): bool {.inline.} =
  while true:
    if s.has:
      if s.cur.next(o): return true
      s.has = false
    var x: T
    if not s.it.next(x): return false
    s.cur = s.f(x); s.has = true
type Item[T] = T
template itemOf(it: typed): typedesc = int
proc sum[I](it: sink I): int {.inline.} =
  var it = it
  var x: int
  while it.next(x): result += x
'''
push='''
iterator items[T](s: SeqIter[T]): T {.inline.} =
  for i in s.i..<s.n: yield s.p[i]
iterator items(s: RangeIter): int {.inline.} =
  for i in s.i..<s.e: yield i
iterator items[I, T, U](s: MapIter[I, T, U]): U {.inline.} =
  mixin items
  for x in s.it.items: yield s.f(x)
iterator items[I, T](s: FilterIter[I, T]): T {.inline.} =
  mixin items
  for x in s.it.items:
    if s.f(x): yield x
iterator items[I, T, J](s: FlatIter[I, T, J]): auto {.inline.} =
  mixin items
  for x in s.it.items:
    let c = s.f(x)
    for y in c.items: yield y
template itemOf(it: typed): typedesc = typeof(items(it), typeOfIter)
proc sum[I](it: sink I): int {.inline.} =
  mixin items
  for x in it.items: result += x
'''
tail='''
proc iter[T](a: seq[T]): SeqIter[T] {.inline.} = SeqIter[T](p: cast[ptr UncheckedArray[T]](if a.len > 0: a[0].unsafeAddr else: nil), n: a.len)
proc iter(a: HSlice[int, int]): RangeIter {.inline.} = RangeIter(i: a.a, e: a.b + 1)
proc mapImpl[I, T, U](it: sink I, _: typedesc[T], f: proc(x: T): U {.closure.}): MapIter[I, T, U] {.inline.} = MapIter[I, T, U](it: it, f: f)
proc filterImpl[I, T](it: sink I, _: typedesc[T], f: proc(x: T): bool {.closure.}): FilterIter[I, T] {.inline.} = FilterIter[I, T](it: it, f: f)
proc flatImpl[I, T, J](it: sink I, _: typedesc[T], f: proc(x: T): J {.closure.}): FlatIter[I, T, J] {.inline.} = FlatIter[I, T, J](it: it, f: f)
template map(it, g: untyped): untyped = mapImpl(it, itemOf(it), g)
template filter(it, g: untyped): untyped = filterImpl(it, itemOf(it), g)
template flatMap(it, g: untyped): untyped = flatImpl(it, itemOf(it), g)
template bench(name: string, body: untyped) =
  var best = high(int64); var r = 0
  for _ in 0..<3:
    let t = getMonoTime()
    r = body
    best = min(best, (getMonoTime() - t).inMilliseconds)
  echo name, "\\t", best, "ms\\t", r
proc main =
  let k = parseInt(paramStr(1))
  let n = 100_000_000
  var a = newSeq[int](1_000_000)
  for i in 0..<a.len: a[i] = i xor k
  bench "range.map.filter loop":
    var s = 0
    for i in 0..<n:
      let y = i xor k
      if y mod 3 == 0: s += y
    s
  bench "range.map.filter lazy": (0..<n).iter.map(x => x xor k).filter(x => x mod 3 == 0).sum
  bench "seq.map x100 loop":
    var s = 0
    for t in 0..<100:
      for x in a: s += x xor t
    s
  bench "seq.map x100 lazy":
    var s = 0
    for t in 0..<100: s += a.iter.map(x => x xor t).sum
    s
  bench "short(3) x1e7 loop":
    var s = 0
    for i in 0..<10_000_000:
      for j in 0..<3: s += i xor j
    s
  bench "short(3) x1e7 lazy":
    var s = 0
    for i in 0..<10_000_000: s += (0..<3).iter.map(j => i xor j).sum
    s
  bench "flatMap 1e7x5 loop":
    var s = 0
    for i in 0..<10_000_000:
      for j in 0..<5: s += i xor j
    s
  bench "flatMap 1e7x5 lazy": (0..<10_000_000).iter.flatMap(i => (0..<5).iter.map(j => i xor j)).sum
main()
'''
for n,m in(('opt',opt),('out',out),('push',push)): open(f'bench_closure_{n}.nim','w').write(head+m+tail)
