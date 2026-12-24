import competition
import competition/breadth_first_search {.all.}
import graph_model
import std/[algorithm, deques, sequtils]

proc referenceBfs(n: int; edges: seq[Arc]; directed: bool; sources: seq[int]): Bfs =
  var adj = newSeq[seq[(int, int)]](n)
  for id, (u, v, _) in edges:
    adj[u].add (v, id)
    if not directed: adj[v].add (u, id)
  result = Bfs(dist: newSeq[Option[int]](n), parent: newSeq[Option[int]](n), parentEdge: newSeq[Option[int]](n))
  var queue = initDeque[int]()
  for s in sources:
    if result.dist[s].isNone:
      result.dist[s] = some(0)
      queue.addLast s
  while queue.len > 0:
    let u = queue.popFirst
    result.order.add u
    for (v, id) in adj[u]:
      if result.dist[v].isNone:
        result.dist[v] = some(result.dist[u].get + 1)
        result.parent[v] = some(u)
        result.parentEdge[v] = some(id)
        queue.addLast v

proc checkTree(tree: Bfs; edges: seq[Arc]; directed: bool; sources: seq[int]; weighted: bool) =
  let n = tree.dist.len
  check tree.parent.len == n and tree.parentEdge.len == n
  check tree.order.mapIt(tree.dist[it]).isSorted
  check tree.order.sorted == (0 ..< n).iter.filter(v => tree.dist[v].isSome).collect
  for v in 0 ..< n:
    if v in sources or tree.dist[v].isNone: check tree.parent[v].isNone and tree.parentEdge[v].isNone
    if tree.dist[v].isNone:
      check tree.pathTo(v).isNone
      continue
    var path = @[v]
    var cost = 0
    while tree.parent[path[^1]].isSome:
      check path.len < n
      let child = path[^1]
      let p = tree.parent[child].get
      let (a, b, w) = edges[tree.parentEdge[child].get]
      check (a, b) == (p, child) or not directed and (b, a) == (p, child)
      let step = if weighted: int(w) else: 1
      check tree.dist[p].get + step == tree.dist[child].get
      cost += step
      path.add p
    check path[^1] in sources and cost == tree.dist[v].get
    check tree.pathTo(v) == some(path.reversed)

proc checkAll(n: int; edges: seq[Arc]; directed: bool; sources: seq[int]): (Bfs, Bfs) =
  let g = graphOf(n, edges, directed)
  let plain = g.bfs(sources)
  check plain == bfs(g, sources.iter)
  check plain == referenceBfs(n, edges, directed, sources)
  check plain.dist == bellmanFord(n, edges, directed, sources, weighted = false)
  plain.checkTree(edges, directed, sources, false)
  let weighted = g.zeroOneBfs(sources)
  check weighted.dist == bellmanFord(n, edges, directed, sources)
  weighted.checkTree(edges, directed, sources, true)
  check g.bfsDistances(sources) == plain.dist and g.zeroOneBfsDistances(sources) == weighted.dist
  for t in 0 ..< n:
    check g.bfsDistance(sources, t) == plain.dist[t]
    check g.zeroOneBfsDistance(sources, t) == weighted.dist[t]
    let goal = g.bfsTo(sources, t)
    check goal.map(r => r.dist) == plain.dist[t] and goal.map(r => r.path) == plain.pathTo(t)
    let zero = g.zeroOneBfsTo(sources, t)
    check zero.map(r => r.dist) == weighted.dist[t]
    if zero.isSome: check g.isSimplePath(zero.get.path, sources, t, zero.get.dist, true)
  (plain, weighted)

proc somes(xs: varargs[int]): seq[Option[int]] = xs.mapIt(if it < 0: none(int) else: some(it))

proc fixed() =
  discard checkAll(0, @[], true, @[])
  discard checkAll(0, @[], false, @[])
  discard checkAll(3, @[(0, 1, 1'u8)], true, @[])
  let (alone, _) = checkAll(3, @[], false, @[1])
  check alone.order == @[1] and alone.pathTo(1) == some(@[1])
  let (back, _) = checkAll(2, @[(0, 1, 1'u8)], true, @[1])
  check back.dist == somes(-1, 0)

proc ties() =
  for (a, b) in [(1, 2), (2, 1)]:
    let (tree, _) = checkAll(4, @[(0, a, 1'u8), (0, b, 1'u8), (1, 3, 1'u8), (2, 3, 1'u8)], false, @[0])
    check tree.pathTo(3) == some(@[0, a, 3])
  for w in [0'u8, 1]:
    let (tree, weighted) = checkAll(2, @[(0, 0, 0'u8), (0, 0, 1'u8), (0, 1, w), (0, 1, 1 - w)], true, @[0])
    check tree.parentEdge[1] == some(2) and weighted.parentEdge[1] == some(2 + int(w))

proc completeAndPath() =
  var edges: seq[Arc]
  for u in 0 ..< 5:
    for v in u + 1 ..< 5: edges.add (u, v, 1'u8)
  let (full, fullWeighted) = checkAll(5, edges, false, @[2])
  check full.order == @[2, 0, 1, 3, 4] and full.parent == somes(2, 2, -1, 2, 2)
  check fullWeighted.dist == full.dist
  let path = (0 ..< 6).toSeq.mapIt((it, it + 1, 0'u8))
  let (middle, zero) = checkAll(7, path, false, @[3])
  check middle.order == @[3, 2, 4, 1, 5, 0, 6] and zero.dist == newSeqWith(7, some(0))
  let (start, _) = checkAll(7, path, false, @[0])
  check start.pathTo(6) == some((0 .. 6).toSeq)

proc sourceColumns() =
  let edges = @[(0, 1, 1'u8), (1, 2, 1'u8), (2, 3, 1'u8), (3, 4, 1'u8), (4, 5, 0'u8)]
  for (a, b) in [(0, 4), (4, 0)]:
    let (tree, _) = checkAll(6, edges, false, @[a, a, b, 5, b])
    check tree.order[0 .. 2] == @[a, b, 5]
    check tree.pathTo(2).get[0] == a and tree.pathTo(3) == some(@[4, 3])
  let g = Graph.undirected(6, edges)
  let all = g.bfs(0 ..< 6)
  check all.order == (0 ..< 6).toSeq and all.dist == newSeqWith(6, some(0)) and all.parent == newSeqWith(6, none(int))
  let s = @[2]
  check g.bfs([2]) == g.bfs(some(2)) and g.bfs(s) == g.bfs(2 ..< 3) and g.bfs(s.iter) == g.bfs(@[2])
  check g.zeroOneBfs([2]) == g.zeroOneBfs(some(2)) and g.zeroOneBfs(s) == g.zeroOneBfs(2 .. 2)
  check g.bfs(newSeq[int]()).order.len == 0 and g.bfs(empty(int)).dist == newSeqWith(6, none(int))
  var calls = 0
  check g.bfs((0 ..< 3).iter.map(x => (inc calls; x))).order == @[0, 1, 2, 3, 4, 5] and calls == 3
  check Graph.undirected(6, edges).bfs([0]).order == (0 ..< 6).toSeq

proc zeroCycles() =
  let (_, cycle) = checkAll(3, @[(0, 1, 0'u8), (1, 2, 0'u8), (2, 0, 0'u8)], true, @[0])
  check cycle.dist == somes(0, 0, 0)
  let (_, later) = checkAll(4, @[(0, 3, 1'u8), (0, 1, 1'u8), (0, 2, 0'u8), (2, 3, 0'u8)], true, @[0])
  check later.dist[3] == some(0) and later.parent[3] == some(2)

proc invalid() =
  let g = Graph.directed(2, [(0, 1, 1)])
  for bad in [2, -1, high(int), low(int)]:
    check raises(g.bfs([0, bad]))
    check raises(g.zeroOneBfs([0, bad]))
    check raises(g.bfsDistances([0, bad]))
    check raises(g.zeroOneBfsDistances([0, bad]))
    check raises(g.bfs([0]).pathTo(bad))
    for (sources, t) in [(@[0, bad], 0), (@[0], bad), (newSeq[int](), bad)]:
      check raises(g.bfsDistance(sources, t))
      check raises(g.zeroOneBfsDistance(sources, t))
      check raises(g.bfsTo(sources, t))
      check raises(g.zeroOneBfsTo(sources, t))
  check raises(Graph.directed(0, newSeq[(int, int)]()).bfsDistance(newSeq[int](), 0))

proc weights() =
  let stop = Graph.directed(3, [(0, 1, 1'u8), (1, 2, 2'u8)])
  check raises(stop.zeroOneBfsDistances([0]))
  check raises(stop.zeroOneBfsDistance([0], 2))
  check raises(stop.zeroOneBfsTo([0], 2))
  check stop.zeroOneBfsDistance([0], 1) == some(1) and stop.zeroOneBfsTo([0], 1).get.path == @[0, 1]
  check stop.bfsDistance([0], 2) == some(2) and stop.bfsTo([0], 2).get.path == @[0, 1, 2]
  for e in [(0, 1, 2'i32), (0, 0, 2'i32), (1, 0, 2'i32), (1, 2, 2'i32), (1, 2, -1'i32)]:
    check raises(Graph.directed(3, [(0, 1, 1'i32), e]).zeroOneBfs([0]))
  check Graph.directed(3, [(0, 1, 1'i64), (2, 0, 2'i64)]).zeroOneBfs([0]).dist == somes(0, 1, -1)
  check Graph.directed(2, [(0, 1, 0'u64)]).zeroOneBfs([0]).dist == somes(0, 0)
  check Graph.directed(3, [(0, 1, 0), (1, 2, 1_000_000_000_000_000_000)]).bfs([0]).dist == somes(0, 1, 2)
  check Graph.directed(2, [(0, 1, "重み")]).bfs([0]).dist == somes(0, 1)

type Bit = object
  odd: bool

proc zero(t: typedesc[Bit]): Bit = Bit(odd: false)
proc one(t: typedesc[Bit]): Bit = Bit(odd: true)

proc customWeight() =
  let g = Graph.directed(3, [(0, 1, Bit(odd: true)), (1, 2, Bit(odd: false))])
  check g.zeroOneBfs([0]).dist == somes(0, 1, 1) and g.zeroOneBfsDistance([0], 2) == some(1)

proc random() =
  var r = Rng(state: 0x54a8_0c25_f857_78b3'u64)
  for n in 1 .. 8:
    for m in 0 .. 20:
      for k in 0 .. 3:
        for _ in 0 ..< 8:
          let edges = r.arcs(n, m, 2)
          let sources = newSeqWith(k, r.next(n))
          for directed in [false, true]:
            try: discard checkAll(n, edges, directed, sources)
            except Defect:
              echo "n=", n, ", edges=", edges, ", directed=", directed, ", sources=", sources
              raise

proc pushBounds() =
  proc bound(n: int; edges: seq[Arc]) =
    for directed in [true, false]:
      let g = graphOf(n, edges, directed)
      for target in [-1, n - 1]:
        var plain: Bfs
        let count = plain.competitionBfsSearch(g, (0 ..< n).iter.stepBy(1000), target, false, true, true)
        check count >= plain.order.len and count <= n
        var weighted: Bfs
        let twice = weighted.competitionBfsSearch(g, (0 ..< n).iter.stepBy(1000), target, true, true, true)
        check twice >= weighted.order.len and twice <= 2 * n
  var dense: seq[Arc]
  for u in 0 ..< 128:
    for v in 0 ..< 128: dense.add (u, v, uint8((u + v) mod 2))
  bound(128, dense)
  var r = Rng(state: 0x7726_b752_33ce_f295'u64)
  bound(500_000, r.arcs(500_000, 500_000, 2))
  let twice = Graph.directed(128, (1 ..< 128).iter.flatMap(v => [(0, v, 1'u8), (0, v, 0'u8)]))
  var tree: Bfs
  let count = tree.competitionBfsSearch(twice, [0, 0].iter, -1, true, true, true)
  check count == 2 * 128 - 1 and tree.order.len == 128 and tree.dist == newSeqWith(128, some(0))
  let path = Graph.directed(3, [(0, 1), (1, 2)])
  var stopped: Bfs
  let pushes = stopped.competitionBfsSearch(path, [0].iter, 1, false, false, false)
  check stopped.dist == somes(0, 1, -1) and pushes == 2

proc longPath() =
  const n = 500_001
  let g = Graph.undirected(n, (1 ..< n).iter.map(i => (i - 1, i, 0'u8)))
  let path = (0 ..< n).toSeq
  let tree = timed("bfs パス", 3, g.bfs([0]))
  check tree.dist == path.mapIt(some(it)) and tree.pathTo(n - 1).get == path
  let zero = g.zeroOneBfs([0])
  check zero.dist[n - 1] == some(0) and zero.pathTo(n - 1).get == path
  check timed("パス全点", 3, g.bfsDistances([0])) == tree.dist
  check timed("パス指定点", 3, g.bfsDistance([0], n - 1)) == some(n - 1)
  check timed("パス復元用", 3, g.bfsTo([0], n - 1)).get.path == path
  check timed("0 パス全点", 3, g.zeroOneBfsDistances([0])) == zero.dist
  check timed("0 パス指定点", 3, g.zeroOneBfsDistance([0], n - 1)) == some(0)
  check timed("0 パス復元用", 3, g.zeroOneBfsTo([0], n - 1)).get.path == path

proc largeRandom() =
  const n = 500_000
  var r = Rng(state: 0x7726_b752_33ce_f295'u64)
  var edges = r.arcs(n, n, 2)
  let sources = (0 ..< n).iter.stepBy(1000).collect
  for directed in [true, false]:
    let g = graphOf(n, edges, directed)
    let label = if directed: "0-1 BFS 有向" else: "0-1 BFS 無向"
    let tree = timed(label, 3, g.zeroOneBfs(sources))
    check tree.dist == bellmanFord(n, edges, directed, sources)
    check timed(label & " 全点", 3, g.zeroOneBfsDistances(sources)) == tree.dist
    check timed(label & " 指定点", 3, g.zeroOneBfsDistance(sources, n - 1)) == tree.dist[n - 1]
    check timed(label & " 復元用", 3, g.zeroOneBfsTo(sources, n - 1)).map(x => x.dist) == tree.dist[n - 1]
  for e in edges.mitems: e[2] = 1
  let g = Graph.undirected(n, edges)
  let tree = timed("bfs 乱択", 3, g.bfs(sources))
  check tree == referenceBfs(n, edges, false, sources)
  check timed("全点", 3, g.bfsDistances(sources)) == tree.dist
  check timed("指定点", 3, g.bfsDistance(sources, n - 1)) == tree.dist[n - 1]
  check timed("復元用", 3, g.bfsTo(sources, n - 1)).map(x => x.dist) == tree.dist[n - 1]

fixed()
ties()
completeAndPath()
sourceColumns()
zeroCycles()
invalid()
weights()
customWeight()
random()
pushBounds()
longPath()
largeRandom()
echo "ok"
