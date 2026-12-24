import competition
import competition/dijkstra {.all.}
import graph_model
import std/[math, sequtils]

proc checkAll(n: int; edges: seq[Arc]; directed: bool; sources: seq[int]) =
  let g = graphOf(n, edges, directed)
  ## `uint8` を超える距離は `none` になる。
  let expected = bellmanFord(n, edges, directed, sources).mapIt(
    if it.isSome and it.get <= 255: some(uint8(it.get)) else: none(uint8))
  let r = g.dijkstra(sources)
  check r.dist == expected and dijkstra(g, sources.iter).dist == expected
  check g.dijkstraDistances(sources) == expected
  check r.parent.len == n and r.parentEdge.len == n
  var seen = newSeq[bool](n)
  var last = 0'u8
  for v in r.order:
    let d = r.dist[v].get
    check not seen[v] and last <= d
    last = d
    if v notin sources:
      let u = r.parent[v].get
      let e = g.edges(u).find(e => some(e.id) == r.parentEdge[v]).get
      check seen[u] and e.to == v and checkedAdd(r.dist[u].get, e.weight) == some(d)
    seen[v] = true
  for v, d in expected:
    check seen[v] == d.isSome
    if d.isNone or v in sources: check r.parent[v].isNone and r.parentEdge[v].isNone
    check g.dijkstraDistance(sources, v) == d
    let goal = g.dijkstraTo(sources, v)
    check goal.map(a => a.dist) == d and r.pathTo(v).isSome == d.isSome
    if d.isSome:
      for path in [r.pathTo(v).get, goal.get.path]:
        check g.isSimplePath(path, sources, v, int(d.get), true)

proc fixed() =
  checkAll(0, @[], true, @[])
  let edges = @[(0, 0, 0'u8), (0, 1, 255'u8), (1, 2, 0'u8), (2, 1, 0'u8), (2, 3, 1'u8), (2, 4, 2'u8), (0, 4, 54'u8),
    (0, 4, 5'u8), (0, 5, 2'u8), (5, 4, 3'u8), (0, 6, 200'u8), (6, 7, 60'u8), (0, 7, 250'u8)]
  for sources in [@[], @[0, 0], @[1, 2, 4], (0 .. 8).toSeq]:
    checkAll(9, edges, true, sources)
    checkAll(9, edges, false, sources)
  let small = Graph.directed(3, [(0, 1, 2), (1, 2, 3)])
  check small.dijkstra([0]) == small.dijkstra(some(0)) and small.dijkstra([0]) == small.dijkstra(0 ..< 1)
  check small.dijkstraDistances(empty(int)) == newSeqWith(3, none(int))
  var calls = 0
  check small.dijkstraDistance((0 ..< 2).iter.map(x => (inc calls; x)), 2) == some(3) and calls == 2
  check Graph.directed(2, [(0, 1, 5)]).dijkstra([0]).pathTo(1) == some(@[0, 1])

proc limitsOf[T: SomeInteger](t: typedesc[T]) =
  let top = high(T)
  check checkedAdd(top, T(0)) == some(top) and checkedAdd(top - 1, T(1)) == some(top)
  check checkedAdd(top, T(1)).isNone and checkedAdd(T(1), top).isNone and checkedAdd(top, top).isNone
  check checkedAdd(T(0), T(0)) == some(T(0)) and checkedAdd(low(T), T(0)) == some(low(T))
  when T is SomeSignedInt:
    check checkedAdd(low(T), T(-1)).isNone and checkedAdd(T(-1), low(T)).isNone and checkedAdd(low(T), low(T)).isNone
    check checkedAdd(low(T), top) == some(T(-1)) and checkedAdd(top, low(T)) == some(T(-1))
    check checkedAdd(low(T) + 1, T(-1)) == some(low(T))
  let g = Graph.directed(4, [(0, 1, top), (1, 2, T(0)), (1, 3, T(1))])
  check g.dijkstraDistances([0]) == @[some(T(0)), some(top), some(top), none(T)]
  check g.dijkstraTo([0], 3).isNone and g.dijkstraDistance([0], 2) == some(top)

proc integers() =
  limitsOf(int)
  limitsOf(int8)
  limitsOf(int16)
  limitsOf(int32)
  limitsOf(int64)
  limitsOf(uint)
  limitsOf(uint8)
  limitsOf(uint16)
  limitsOf(uint32)
  limitsOf(uint64)
  for a in low(int8) .. high(int8):
    for b in low(int8) .. high(int8):
      let c = int(a) + int(b)
      check checkedAdd(a, b) == (if c in -128 .. 127: some(int8(c)) else: none(int8))
  for a in 0'u8 .. 255'u8:
    for b in 0'u8 .. 255'u8:
      let c = int(a) + int(b)
      check checkedAdd(a, b) == (if c < 256: some(uint8(c)) else: none(uint8))

proc floats() =
  let g = Graph.directed(4, [(0, 1, 0.5), (1, 2, 0.25), (0, 2, 1.0), (2, 3, Inf)])
  check g.dijkstraDistances([0]) == @[some(0.0), some(0.5), some(0.75), some(Inf)]
  check g.dijkstraTo([0], 2).get.path == @[0, 1, 2]
  check Graph.directed(2, [(0, 1, 0.5'f32)]).dijkstraDistance([0], 1) == some(0.5'f32)
  const top = 1.7976931348623157e308
  check checkedAdd(top, top).isNone and checkedAdd(top, 0.0) == some(top) and checkedAdd(Inf, 1.0) == some(Inf)
  check checkedAdd(-top, -top).isNone and checkedAdd(3e38'f32, 3e38'f32).isNone and checkedAdd(0.5, 0.25) == some(0.75)
  check Graph.directed(3, [(0, 1, top), (1, 2, top)]).dijkstraDistances([0]) == @[some(0.0), some(top), none(float)]
  for bad in [NaN, -0.5, -Inf]: check raises(Graph.directed(2, [(0, 1, bad)]).dijkstra([0]))
  check Graph.directed(2, [(0, 1, -0.0)]).dijkstraDistance([0], 1) == some(0.0)

type Toll = object
  yen, minutes: int

proc zero(t: typedesc[Toll]): Toll = Toll()
proc `<`(a, b: Toll): bool = (a.yen, a.minutes) < (b.yen, b.minutes)
proc checkedAdd(a, b: Toll): Option[Toll] = some(Toll(yen: a.yen + b.yen, minutes: a.minutes + b.minutes))

proc unreachedOrSettled() =
  ## NaN・負の重みは、走査した辺だけで検査する。
  let g = Graph.directed(4, [(0, 1, 1.0), (1, 0, NaN), (2, 3, NaN), (2, 3, -1.0)])
  check g.dijkstraDistance([0], 1) == some(1.0) and raises(g.dijkstra([0])) and raises(g.dijkstra([2]))
  let h = Graph.directed(4, [(0, 1, 1.0), (2, 3, NaN)])
  check h.dijkstraDistances([0]) == @[some(0.0), some(1.0), none(float), none(float)]
  ## `Inf` の辺は通れる。有限の辺だけの経路が上限を超えて捨てられても、距離 `Inf` の経路は残る。
  let far = Graph.directed(4, [(0, 1, 1e308), (1, 3, 1e308), (0, 2, Inf), (2, 3, 1e308)]).dijkstra([0])
  check far.dist == @[some(0.0), some(1e308), some(Inf), some(Inf)] and far.pathTo(3) == some(@[0, 2, 3])
  let empty = Graph.directed(0, newSeq[(int, int, int)]())
  check empty.dijkstra(newSeq[int]()).order.len == 0 and empty.dijkstraDistances(newSeq[int]()).len == 0
  check raises(empty.dijkstra([0])) and raises(empty.dijkstraDistance(newSeq[int](), 0))

proc customWeight() =
  let g = Graph.undirected(3, [(0, 1, Toll(yen: 1, minutes: 5)), (1, 2, Toll(yen: 1, minutes: 5)),
    (0, 2, Toll(yen: 2, minutes: 9))])
  check g.dijkstraDistance([0], 2) == some(Toll(yen: 2, minutes: 9)) and g.dijkstraTo([0], 2).get.path == @[0, 2]
  check raises(Graph.directed(2, [(0, 1, Toll(yen: -1))]).dijkstraDistances([0]))

proc invalid() =
  let g = Graph.directed(3, [(0, 1, 1'i32), (1, 2, -1'i32)])
  check g.dijkstraDistance([0], 1) == some(1'i32) and g.dijkstraTo([0], 1).get.path == @[0, 1]
  check g.dijkstraDistances([2]) == @[none(int32), none(int32), some(0'i32)]
  check raises(g.dijkstra([0]))
  check raises(g.dijkstraDistances([0]))
  check raises(g.dijkstraTo([0], 2))
  check raises(g.dijkstraDistance([0], 2))
  for bad in [3, -1, high(int), low(int)]:
    check raises(g.dijkstra([2, bad]))
    check raises(g.dijkstraDistances([2, bad]))
    check raises(g.dijkstra([2]).pathTo(bad))
    for (sources, t) in [(@[2, bad], 2), (@[2], bad), (newSeq[int](), bad)]:
      check raises(g.dijkstraDistance(sources, t))
      check raises(g.dijkstraTo(sources, t))

proc random() =
  for seed in 1 .. 1000:
    var r = Rng(state: uint64(seed))
    let n = r.next(10) + 1
    let m = r.next(50)
    let edges = r.arcs(n, m, 256)
    let sources = newSeqWith(r.next(2 * n), r.next(n))
    for directed in [false, true]:
      try: checkAll(n, edges, directed, sources)
      except Defect:
        echo "seed=", seed, ", n=", n, ", directed=", directed, ", edges=", edges, ", sources=", sources
        raise

proc pushBounds() =
  const n = 200_000
  const m = 500_000
  let g = Graph.directed(n,
    (0 ..< m - n + 2).iter.map(i => (0, 1, uint64(m - i))).chain((1 ..< n - 1).iter.map(v => (v - 1, v, 1'u64))))
  for goal in [-1, 1, n - 2, n - 1]:
    var r: Dijkstra[uint64]
    let pushes = r.competitionDijkstraSearch(g, [0, 0].iter, goal, false, false)
    check pushes <= n + m and (goal >= 0 or pushes == m + 1)
    let t = if goal < 0: n - 2 else: goal
    check r.dist[t] == (if t < n - 1: some(uint64(t)) else: none(uint64))

proc limits() =
  const n = 200_000
  const m = 500_000
  let g = Graph.directed(n, (1 ..< n - 1).iter.map(v => (v - 1, v, 1'u64))
    .chain((0 ..< m - n + 2).iter.map(i => (0, 1 + i mod (n - 2), 1_000_000_000'u64))))
  let expected = (0 ..< n).toSeq.mapIt(if it < n - 1: some(uint64(it)) else: none(uint64))
  for t in [n - 2, n - 1]:
    let r = timed("復元用", 5, g.dijkstraTo([0], t))
    check r.map(a => a.dist) == expected[t]
    if r.isSome: check r.get.path == (0 ..< n - 1).toSeq
    check timed("指定点", 5, g.dijkstraDistance([0], t)) == expected[t]
  check timed("全点と木", 5, g.dijkstra([0])).dist == expected
  check timed("全点", 5, g.dijkstraDistances([0])) == expected

fixed()
integers()
floats()
unreachedOrSettled()
customWeight()
invalid()
random()
pushBounds()
limits()
echo "ok"
