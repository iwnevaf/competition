import competition
import graph_model
import std/[sequtils, strutils]

proc checkGraph[W](g: Graph[W]; n: int; edges: seq[(int, int, W)]; undirected: bool) =
  var expected = newSeq[seq[Edge[W]]](n)
  for id, (u, v, w) in edges:
    when W is Unit:
      expected[u].add Edge[W](to: v, id: id)
      if undirected: expected[v].add Edge[W](to: u, id: id)
    else:
      expected[u].add Edge[W](to: v, weight: w, id: id)
      if undirected: expected[v].add Edge[W](to: u, weight: w, id: id)
  let label = "n=" & $n & ", edges=" & $edges & ", undirected=" & $undirected
  doAssert g.vertexCount == n and g.edgeCount == edges.len, label
  for u, row in expected:
    let to = row.mapIt(it.to)
    doAssert g.edges(u) == row and g.edges(u).len == row.len and g.degree(u) == row.len, label
    doAssert g.edges(u).collect == row, label
    doAssert g.neighbors(u).collect == to and g.neighbors(u).iterLen == to.len, label
    doAssert g.neighbors(u).rev.collect == to.iter.rev.collect, label
    var looped: seq[int]
    for v in g.neighbors(u): looped.add v
    doAssert looped == to, label
    for i, e in row: doAssert g.edges(u)[i].weight == e.weight, label

proc checkUnweighted(n: int; pairs: seq[(int, int)]) =
  let triples = pairs.mapIt((it[0], it[1], ()))
  for g in [Graph.directed(n, pairs), Graph.directed(n, pairs.iter), Graph.directed(n, triples),
      Graph.directed(n, pairs.mapIt((int32(it[0]), int32(it[1]))))]: g.checkGraph(n, triples, false)
  for g in [Graph.undirected(n, pairs), Graph.undirected(n, pairs.iter), Graph.undirected(n, triples),
      Graph.undirected(n, pairs.iter.map((u, v) => (u, v)))]: g.checkGraph(n, triples, true)

proc fixed() =
  checkUnweighted(0, @[])
  checkUnweighted(1, @[])
  checkUnweighted(5, @[(1, 3)])
  checkUnweighted(2, @[(0, 1), (0, 1)])
  checkUnweighted(1, @[(0, 0)])
  let pairs = @[(2, 1), (1, 0), (1, 1), (0, 1), (1, 2), (1, 0)]
  checkUnweighted(3, pairs)
  checkUnweighted(3, pairs.iter.rev.collect)
  let loop = Graph.undirected(1, [(0, 0)])
  check loop.degree(0) == 2 and loop.edgeCount == 1 and loop.edges(0).map(e => e.id).collect == @[0, 0]
  check Graph.directed(1, [(0, 0)]).degree(0) == 1

proc edgeTypes() =
  let g: Graph[Unit] = Graph.directed(2, @[(0, 1)])
  check g.edges(0)[0].weight == ()
  check sizeof(Edge[Unit]) == 2 * sizeof(int)
  let named: Graph[int] = Graph.directed(2, @[(a: 0, b: 1, cost: 7)])
  check named.edges(0)[0].weight == 7
  let nested: Graph[(int, string)] = Graph.undirected(2, @[(0, 1, (3, "x"))])
  check nested.edges(1)[0].weight == (3, "x")
  ## 重みなしの `weight` も、式を 1 回だけ評価する。
  var calls = 0
  check (inc calls; g.edges(0)[0]).weight == () and calls == 1
  check raises(g.edges(0)[1].weight) and raises(g.edges(2)[0].weight)
  let undefined = default(Graph[int])
  check undefined.vertexCount == 0 and undefined.edgeCount == 0 and raises(undefined.degree(0))
  check undefined.dijkstraDistances(newSeq[int]()).len == 0 and undefined.bfs(newSeq[int]()).dist.len == 0
  check not compiles(Graph.directed(2, @[(0.0, 1.0)])) and not compiles(Graph.directed(2, @[('a', 'b')]))
  check not compiles(Graph.directed(2, @[(0, 1.0, 1)])) and compiles(Graph.directed(2, @[(0'u8, 1'i32, 1.0)]))
  check not compiles(Graph.directed(2, @[1, 2]))
  check not compiles(Graph.directed(2, @[(1, 2, 3, 4)]))
  let one = some((1, 0))
  check Graph.directed(2, one).neighbors(1).collect == @[0]
  check Graph.directed(3, (0 ..< 2).iter.map(i => (i, i + 1))).neighbors(1).collect == @[2]

proc invalid() =
  for n in [0, 2]:
    for edge in [(0, n), (n, 0), (0, high(int)), (high(int), 0), (0, -1), (-1, 0), (low(int), 0)]:
      check raises(Graph.directed(n, [edge]))
      check raises(Graph.undirected(n, [edge]))
      check raises(Graph.directed(n, [(edge[0], edge[1], "w")]))
    let g = Graph.directed(n, newSeq[(int, int)]())
    for u in [n, -1, high(int), low(int)]:
      check raises(g.edges(u).len)
      check raises(g.neighbors(u).count)
      check raises(g.degree(u))
      check raises(Graph.directed(n, newSeq[(int, int)]()).edges(u).count)
  check raises(Graph.directed(-1, newSeq[(int, int)]()))
  check raises(Graph.directed(high(int), newSeq[(int, int)]()))

proc strings() =
  let edges = @[(1, 0, "a"), (0, 0, "b"), (1, 0, "c".repeat(50))]
  Graph.directed(2, edges).checkGraph(2, edges, false)
  Graph.undirected(2, edges).checkGraph(2, edges, true)
  Graph.undirected(2, edges.iter.map(e => (e[0], e[1], e[2] & ""))).checkGraph(2, edges, true)
  check edges[2][2].len == 50

var copies: int

type Counted = object
  v: int

proc `=copy`(a: var Counted; b: Counted) =
  inc copies
  a.v = b.v

proc weightCopies() =
  var calls = 0
  proc make(i: int): (int, int, Counted) =
    inc calls
    (0, 1, Counted(v: i))
  copies = 0
  let directed = Graph.directed(2, (0 ..< 10).iter.map(i => make(i)))
  check calls == 10 and copies == 0
  let undirected = Graph.undirected(2, (0 ..< 10).iter.map(i => make(i)))
  check calls == 20 and copies == 10
  for i in 0 ..< 10:
    check directed.edges(0)[i].weight.v == i and undirected.edges(1)[i].weight.v == i
  var sum = 0
  for e in directed.edges(0): sum += e.weight.v
  check sum == 45 and copies == 10

proc visitsOnceInOrder() =
  let data = @[0, 1, 1, 2, 2, 0]
  var at = 0
  proc read(): int =
    result = data[at]
    inc at
  let g = Graph.undirected(3, (0 ..< 3).iter.map(_ => (read(), read())))
  check at == 6
  g.checkGraph(3, @[(0, 1, ()), (1, 2, ()), (2, 0, ())], true)
  var unsized: seq[int]
  let h = Graph.directed(4, (0 ..< 4).iter.inspect(i => unsized.add(i)).filter(i => i != 1).map(i => (i, 0, i)))
  check unsized == @[0, 1, 2, 3]
  h.checkGraph(4, @[(0, 0, 0), (2, 0, 2), (3, 0, 3)], false)

proc fromScanner() =
  let sc = initScanner("0 1 1 2 2 0 3 0 1 5 1 2 7 2 0 1 0 2")
  Graph.undirected(3, (0 ..< 3).iter.map(_ => (sc.nextInt, sc.nextInt))).checkGraph(
    3, @[(0, 1, ()), (1, 2, ()), (2, 0, ())], true)
  let g = Graph.directed(3, sc.readSeq(sc.nextInt, s => (s.nextInt, s.nextInt, s.nextInt)))
  g.checkGraph(3, @[(0, 1, 5), (1, 2, 7), (2, 0, 1)], false)
  check g.bfs(sc.readSeq(1, s => s.nextInt)).order == @[0, 1, 2]
  check g.dijkstraDistances((0 ..< 1).iter.map(_ => sc.nextInt)) == @[some(1), some(6), some(0)]
  check g.dfs(initScanner("1 0").ints(2)).preorder == @[1, 2, 0]

proc make(n: int): auto = Graph.undirected(n, (1 ..< n).iter.map(v => (v - 1, v, "edge " & $v & " ".repeat(30))))

proc neighborsOf(g: Graph; u: int): auto = g.neighbors(u)

proc lifetimes() =
  let row = make(100).edges(50)
  let to = make(100).neighbors(50)
  let noise = newSeqWith(100, make(100))
  check row.map(e => e.weight.len).collect == @[37, 37]
  check to.collect == @[49, 51] and to.rev.collect == @[51, 49]
  check make(5).edges(2).map(e => e.weight.strip).collect == @["edge 2", "edge 3"]
  var total = 0
  for e in make(100).edges(50): total += e.weight.len
  for v in make(100).neighbors(50): total += v
  check total == 174
  let copy = row
  check copy.count == 2 and noise.len == 100
  var g = make(3)
  let edges = @[1]
  let neighbors = g.neighborsOf(1).collect
  check edges.len + g.edges(1).len == 3 and neighbors == g.neighbors(1).collect
  let two = (0 ..< 3).iter.flatMap(u => g.neighbors(u)).collect
  check two == @[1, 0, 2, 1]

proc random() =
  var r = Rng(state: 0xd6e8_feb8_6659_fd93'u64)
  for n in 0 .. 8:
    for m in 0 .. (if n == 0: 0 else: 20):
      for _ in 0 ..< 32:
        var edges: seq[(int, int, uint64)]
        for _ in 0 ..< m:
          let u = r.next(n)
          let v = r.next(n)
          edges.add (u, v, r.nextWord)
        Graph.directed(n, edges).checkGraph(n, edges, false)
        Graph.undirected(n, edges).checkGraph(n, edges, true)

proc large() =
  const n = 500_000
  let visited = timed("構築と全辺の走査", 3):
    let g = Graph.undirected(n, (0 ..< n).iter.map(id => (id * 997 mod n, (id * 997 mod n + 1) mod n, uint64(id) + 1)))
    var visited = 0
    for u in 0 ..< n:
      let row = g.edges(u)
      doAssert row.len == 2 and row[0].id < row[1].id and row[1].id < n
      for e in row:
        let a = e.id * 997 mod n
        let b = (a + 1) mod n
        doAssert (u, e.to) == (a, b) or (u, e.to) == (b, a)
        doAssert e.weight == uint64(e.id) + 1
        inc visited
    visited
  check visited == 2 * n

fixed()
edgeTypes()
invalid()
strings()
weightCopies()
visitsOnceInOrder()
fromScanner()
lifetimes()
random()
large()
echo "ok"
