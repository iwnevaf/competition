import competition
import competition/depth_first_search {.all.}
import graph_model
import std/[algorithm, sequtils]

type Pair = (int, int)

proc recursive(n: int; edges: seq[Pair]; directed: bool; roots: seq[int]): Dfs =
  ## 完全二分木など、浅いグラフだけに使う再帰版。
  var adj = newSeq[seq[Pair]](n)
  for i, (u, v) in edges:
    adj[u].add (v, i)
    if not directed: adj[v].add (u, i)
  var tree = Dfs(parent: newSeq[Option[int]](n), parentEdge: newSeq[Option[int]](n), depth: newSeq[Option[int]](n))
  proc visit(tree: var Dfs; u, d: int) =
    tree.preorder.add u
    tree.depth[u] = some(d)
    for (v, i) in adj[u]:
      if tree.depth[v].isNone:
        tree.parent[v] = some(u)
        tree.parentEdge[v] = some(i)
        tree.visit(v, d + 1)
    tree.postorder.add u
  for r in roots:
    if tree.depth[r].isNone: tree.visit(r, 0)
  tree

proc checkAll(n: int; edges: seq[Pair]; directed: bool; roots: seq[int]): Dfs =
  let g = graphOf(n, edges, directed)
  let tree = g.dfs(roots)
  check tree == dfs(g, roots.iter) and tree == recursive(n, edges, directed, roots)
  check tree.preorder.sorted == tree.postorder.sorted
  check tree.preorder.sorted == (0 ..< n).iter.filter(v => tree.depth[v].isSome).collect
  for v in 0 ..< n:
    if tree.depth[v].isNone:
      check tree.pathTo(v).isNone
      continue
    let path = tree.pathTo(v).get
    check path.len == tree.depth[v].get + 1 and path[^1] == v
    check path[0] in roots and tree.parent[path[0]].isNone and tree.parentEdge[path[0]].isNone
    for i in 1 ..< path.len:
      let (p, u) = (path[i - 1], path[i])
      let e = edges[tree.parentEdge[u].get]
      check tree.parent[u] == some(p) and (e == (p, u) or not directed and e == (u, p))
  tree

proc somes(xs: varargs[int]): seq[Option[int]] = xs.mapIt(if it < 0: none(int) else: some(it))

proc fixed() =
  discard checkAll(0, @[], false, @[])
  discard checkAll(1, @[], false, @[0])
  discard checkAll(3, @[(0, 1)], true, @[])
  let several = checkAll(5, @[(0, 1), (3, 1)], false, @[2, 0, 1, 0])
  check several.preorder == @[2, 0, 1, 3] and several.postorder == @[2, 3, 1, 0]
  check several.depth == somes(0, 1, 0, 2, -1)
  let forest = checkAll(6, @[(0, 4), (1, 3), (2, 4)], false, (0 ..< 6).toSeq)
  check forest.preorder == @[0, 4, 2, 1, 3, 5] and forest.parent.countIt(it.isNone) == 3

proc siblings() =
  for (a, b) in [(1, 2), (2, 1)]:
    let tree = checkAll(3, @[(0, a), (0, b), (1, 2)], false, @[0])
    check tree.preorder == @[0, a, b] and tree.parent[b] == some(a)
  let full = checkAll(4, @[(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)], false, @[0])
  check full.pathTo(3) == some(@[0, 1, 2, 3])
  check checkAll(2, @[(0, 1), (0, 1), (1, 1)], true, @[0, 1, 0]).parentEdge == somes(-1, 0)
  let cycle = checkAll(4, @[(0, 1), (1, 2), (2, 0), (0, 2), (0, 3), (3, 2)], true, @[0])
  check cycle.parentEdge == somes(-1, 0, 1, 4)
  discard checkAll(2, @[(0, 1)], true, @[1])

proc shapes() =
  let edges = @[(0, 1), (2, 1), (1, 4), (2, 3), (3, 4)]
  let dag = checkAll(5, edges, true, @[0, 1, 2, 3, 4])
  var rank: array[5, int]
  for (i, v) in dag.postorder.iter.rev.enumerate: rank[v] = i
  check edges.allIt(rank[it[0]] < rank[it[1]])
  let path = (1 ..< 7).toSeq.mapIt((it - 1, it))
  check checkAll(7, path, false, @[3]).preorder == @[3, 2, 1, 0, 4, 5, 6]
  let star = (1 ..< 7).toSeq.mapIt((0, it))
  check checkAll(7, star, false, @[0]).preorder == (0 ..< 7).toSeq
  check checkAll(7, star, false, @[2]).depth.iter.map(d => d.get).max == some(2)

proc rootColumns() =
  let g = Graph.directed(2, @[(0, 1, "重み")])
  let tree = g.dfs([0])
  check tree == g.dfs(@[0]) and tree == g.dfs(0 ..< 1) and tree == g.dfs([0].iter) and tree == g.dfs(some(0))
  check tree == Graph.directed(2, @[(0, 1)]).dfs(once(0)) and g.dfs(empty(int)).preorder.len == 0
  var calls = 0
  check g.dfs((0 ..< 2).iter.map(x => (inc calls; x))) == tree and calls == 2
  for bad in [2, -1, high(int), low(int)]:
    check raises(g.dfs([0, bad]))
    check raises(tree.pathTo(bad))

proc random() =
  var r = Rng(state: 0x1dfe_434c_d51a_4c2f'u64)
  proc edgeOf(r: var Rng; n: int): Pair =
    result[0] = r.next(n)
    result[1] = r.next(n)
  for n in 0 .. 8:
    for m in 0 .. (if n == 0: 0 else: 20):
      for _ in 0 ..< 8:
        let edges = newSeqWith(m, r.edgeOf(n))
        for k in 0 .. (if n == 0: 0 else: 4):
          let roots = if k == 4: (0 ..< n).toSeq else: newSeqWith(k, r.next(n))
          for directed in [false, true]:
            try: discard checkAll(n, edges, directed, roots)
            except Defect:
              echo "n=", n, ", edges=", edges, ", directed=", directed, ", roots=", roots
              raise

proc subtrees() =
  var r = Rng(state: 0x308c_065d_0289_1477'u64)
  for n in 1 .. 30:
    for _ in 0 ..< 16:
      let edges = (1 ..< n).toSeq.mapIt((r.next(it), it))
      let root = r.next(n)
      let tree = checkAll(n, edges, false, @[root])
      for u in 0 ..< n:
        let subtree = (0 ..< n).toSeq.filterIt(u in tree.pathTo(it).get)
        let start = tree.preorder.find(u)
        let last = tree.postorder.find(u)
        doAssert tree.preorder[start ..< start + subtree.len].sorted == subtree, $edges & " " & $root
        doAssert tree.postorder[last - subtree.len + 1 .. last].sorted == subtree, $edges & " " & $root

proc binaryTree() =
  const n = (1 shl 19) - 1
  let edges = (1 ..< n).toSeq.mapIt(((it - 1) div 2, it))
  check Graph.undirected(n, edges).dfs([0]) == recursive(n, edges, false, @[0])

proc scansOnce() =
  const n = 500_000
  const handle = 250_000
  let broom = Graph.undirected(n + 1, (1 .. n).iter.map(v => (min(v - 1, handle), v)))
  var tree: Dfs
  let count = tree.competitionTraverse(broom, [0].iter)
  check tree.depth[n] == some(handle + 1) and count == 2 * n
  var r = Rng(state: 0x63a2_7889_c61f_7295'u64)
  let edges = r.arcs(n, n, 1)
  for (g, want) in [(Graph.directed(n, edges), n), (Graph.undirected(n, edges), 2 * n)]:
    var forest: Dfs
    check forest.competitionTraverse(g, (0 ..< n).iter) == want

proc forest(label: string; g: Graph): Dfs =
  result = timed(label, 3, g.dfs(0 ..< g.vertexCount))
  check result.preorder.len == g.vertexCount and result.postorder.len == g.vertexCount

proc deepPaths() =
  const n = 500_000
  let order = (0 ..< n).toSeq
  for reverse in [false, true]:
    let g = Graph.undirected(n, (1 ..< n).iter.map(i => (if reverse: (n - i - 1, n - i) else: (i - 1, i))))
    let tree = forest("深いパス", g)
    check tree.depth[n - 1] == some(n - 1) and tree.pathTo(n - 1).get == order
    check tree.postorder == order.reversed
  let path = Graph.directed(n, (1 ..< n).iter.map(v => (v - 1, v)))
  check path.dfs([n - 1]).preorder == @[n - 1] and path.dfs([0]).depth[n - 1] == some(n - 1)
  var r = Rng(state: 0x63a2_7889_c61f_7295'u64)
  let g = Graph.undirected(n, r.arcs(n, n, 1).iter.map((u, v, _) => (u, v)))
  let tree = forest("乱択", g)
  for v in 0 ..< n:
    if tree.parent[v].isSome:
      let p = tree.parent[v].get
      doAssert tree.depth[v].get == tree.depth[p].get + 1
      doAssert g.edges(p).any(e => e.to == v and some(e.id) == tree.parentEdge[v])
    else: doAssert tree.depth[v] == some(0)

fixed()
siblings()
shapes()
rootColumns()
random()
subtrees()
binaryTree()
scansOnce()
deepPaths()
echo "ok"
