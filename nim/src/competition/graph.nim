import std/algorithm
import std/typetraits
import competition/lambda
import competition/lazy_iterator

type
  Unit* = tuple[]
    ## 重みなしの辺の重みの型。値は `()`。重みなしのグラフは `Graph[Unit]` になる。
  Edge*[W] = object
    ## 頂点 `u` から出ていく辺。`g.edges(u)` の要素で、始点 `u` は持たない。
    to*: int
      ## 行き先の頂点。
    id*: int
      ## 辺の添字。グラフを作るときに渡した順に 0 から付く。無向辺は、どちらの向きでも同じ値になる。
    when W isnot Unit:
      weight*: W
        ## 重み。重みなしのグラフでも `e.weight` と書け、`()` になる。
  Graph*[W] = object
    ## 頂点が `0 ..< n` で、辺が重み `W` を持つグラフ。重みなしなら `Graph[Unit]`。
    ##
    ## `i` 番目の辺 `(u, v, w)` は、有向なら `u` から出る辺、無向なら `u` と `v` の両方から出る辺になる。
    ## 並行辺と自己ループも持てる。作った後に辺を変えることはできない。
    ##
    ## - 作る: `Graph.directed(n, edges)`（有向）・`Graph.undirected(n, edges)`（無向）
    ## - 調べる: `edges`・`neighbors`・`degree`・`vertexCount`・`edgeCount`
    ## - 探索する: `bfs`・`zeroOneBfs`・`dfs`・`dijkstra`
    ##
    ## ```nim
    ## # 重みなしの無向グラフ
    ## let g = Graph.undirected(4, [(0, 1), (1, 2), (1, 3)])
    ## doAssert g.neighbors(1).collect == @[0, 2, 3]
    ##
    ## # 重み付きの有向グラフ
    ## let h = Graph.directed(3, [(0, 1, 5), (0, 2, 7)])
    ## doAssert h.edges(0).map(e => e.weight).sum == 12
    ## ```
    start: seq[int]
    adj: seq[Edge[W]]
    count: int

proc weight*(e: Edge[Unit]): Unit {.inline.} =
  ## 重みなしの辺の重み `()` を返す。
  ()

template competitionWeightOf(E: typedesc): typedesc =
  ## 辺の組 `E` の重みの型。
  when E isnot tuple: {.error: "辺は (u, v) か (u, v, w) の組で渡す".}
  elif typeof(competitionArgOf(E)[0]) isnot SomeInteger or typeof(competitionArgOf(E)[1]) isnot SomeInteger:
    {.error: "辺の端点は整数で渡す".}
  elif tupleLen(E) == 2: Unit
  elif tupleLen(E) == 3: typeof(competitionArgOf(E)[2])
  else: {.error: "辺は (u, v) か (u, v, w) の組で渡す".}

template competitionWeight(e: untyped): untyped =
  when tupleLen(typeof(e)) == 2: ()
  else: e[2]

proc competitionEdgeOf*[W](v, id: int; w: sink W): Edge[W] {.inline.} =
  ## 行き先が `v` の辺。
  when W is Unit: Edge[W](to: v, id: id)
  else: Edge[W](to: v, id: id, weight: w)

proc competitionAddArc[W](g: var Graph[W]; positions: var seq[int]; u, v: int; w: sink W) {.inline.} =
  ## 並べ替える前の列に、`u` から `v` への要素を加える。
  inc g.start[u]
  positions.add u
  g.adj.add competitionEdgeOf(v, g.count, w)

proc competitionBuildGraph[X](n: int; edges: X; undirected: static bool): auto =
  ## `directed`・`undirected` の本体。始点ごとに、入力順を保って並べる。
  mixin iterPull, iterEach
  type W = competitionWeightOf(IterItem(X))
  doAssert n >= 0 and n < high(int), "頂点数が範囲外"
  var g = Graph[W](start: newSeq[int](n + 1))
  var positions: seq[int]
  when iterSized(X):
    const directions = if undirected: 2 else: 1
    g.adj = newSeqOfCap[Edge[W]](iterLen(edges) * directions)
    positions = newSeqOfCap[int](iterLen(edges) * directions)

  template put(e, lastWeight: untyped) =
    let (u, v) = (int(e[0]), int(e[1]))
    doAssert u >= 0 and u < n and v >= 0 and v < n,
      "辺 " & $g.count & " の端点 (" & $u & ", " & $v & ") が 0 ..< " & $n & " の範囲外"
    when undirected:
      g.competitionAddArc(positions, u, v, competitionWeight(e))
      g.competitionAddArc(positions, v, u, lastWeight)
    else: g.competitionAddArc(positions, u, v, lastWeight)
    inc g.count

  when iterLends(X):
    for e in edges.iterEach: put(e, competitionWeight(e))
  else:
    var it = edges
    var e: IterItem(X)
    while it.iterPull(e): put(e, move(e[2]))

  for u in 1 .. n: g.start[u] += g.start[u - 1]
  for i in countdown(positions.high, 0):
    let u = positions[i]
    dec g.start[u]
    positions[i] = g.start[u]
  for i in 0 ..< positions.len:
    while positions[i] != i:
      let j = positions[i]
      swap(g.adj[i], g.adj[j])
      swap(positions[i], positions[j])
  g

proc competitionGraphOf*[W](start: sink seq[int]; adj: sink seq[Edge[W]]): Graph[W] =
  ## 始点の昇順に並んだ辺から有向グラフを作る。頂点 `u` の辺は `adj[start[u] ..< start[u + 1]]`。
  let count = adj.len
  Graph[W](start: start, adj: adj, count: count)

proc directed*[E](G: typedesc[Graph]; n: int; edges: E): auto =
  ## 頂点数 `n` と辺の列を受け取り、有向グラフを返す。`i` 番目の辺 `(u, v)` か `(u, v, w)` は、`u` から `v` への添字 `i` の辺になる。
  ##
  ## 端点は `0 ..< n` とし、それ以外があれば `Defect`。`n` が負か `high(int)` でも `Defect`。`edges` は 1 回だけ先頭から読む。`O(n + m)`。
  ## 辺がないときは `newSeq[(int, int)]()` のように型を書いて渡す（`[]` は型が決まらない）。
  ##
  ## ```nim
  ## let g = Graph.directed(3, [(0, 1), (0, 2), (2, 0)])
  ## doAssert g.neighbors(0).collect == @[1, 2]
  ## doAssert g.degree(1) == 0
  ## ```
  mixin iter
  competitionBuildGraph(n, iter(edges), false)

proc undirected*[E](G: typedesc[Graph]; n: int; edges: E): auto =
  ## 頂点数 `n` と辺の列を受け取り、無向グラフを返す。`i` 番目の辺 `(u, v)` か `(u, v, w)` は、`u` から `v` と `v` から `u` の両方の辺になり、どちらも添字 `i` を持つ。
  ##
  ## 自己ループは、同じ頂点から出る辺として 2 回続けて現れる。
  ## 端点は `0 ..< n` とし、それ以外があれば `Defect`。`n` が負か `high(int)` でも `Defect`。`edges` は 1 回だけ先頭から読む。`O(n + m)`。
  ## 辺がないときは `newSeq[(int, int)]()` のように型を書いて渡す（`[]` は型が決まらない）。
  ##
  ## ```nim
  ## let g = Graph.undirected(3, [(0, 1), (0, 2)])
  ## doAssert g.neighbors(0).collect == @[1, 2]
  ## doAssert g.neighbors(1).collect == @[0]
  ## ```
  mixin iter
  competitionBuildGraph(n, iter(edges), true)

proc vertexCount*[W](g: Graph[W]): int {.inline.} =
  ## 頂点数 `n` を返す。`var` で宣言しただけのグラフでは 0。`O(1)`。
  max(g.start.len - 1, 0)

proc edgeCount*[W](g: Graph[W]): int {.inline.} =
  ## 作るときに渡した辺の数 `m` を返す。無向辺も 1 本と数える。`O(1)`。
  g.count

{.push boundChecks: off, overflowChecks: off.}
proc competitionEdges*[W](g: Graph[W]; u: int): ViewIter[Edge[W]] {.inline.} =
  ## `edges` の本体。`g` を参照する。
  doAssert u >= 0 and u < g.start.len - 1, "頂点が範囲外"
  toOpenArray(g.adj, g.start[u], g.start[u + 1] - 1).iter
{.pop.}

proc competitionNeighbors*[W](g: Graph[W]; u: int): auto {.inline.} =
  ## `neighbors` の本体。`g` を参照する。
  g.competitionEdges(u).map(e => e.to)

template competitionGraphView(g, u, view: untyped): untyped =
  ## `g` が変数なら参照し、一時的な値なら所有する。
  when compiles(addr g): view(g, u)
  else:
    block:
      let owner = competitionHold(g)
      competitionHeld(owner, view(owner[], u))

template edges*[W](g: Graph[W]; u: int): untyped =
  ## 頂点 `u` から出ていく辺を、添字の昇順に返す遅延イテレータ。並行辺もすべて含む。
  ##
  ## `g` が変数なら `len`・`[]` も使えるビューになり、`g` より長く使えない。
  ## `u` が `0 ..< n` の外なら `Defect`。作るのは `O(1)`。
  competitionGraphView(g, u, competitionEdges)

template neighbors*[W](g: Graph[W]; u: int): untyped =
  ## 頂点 `u` から出ていく辺の行き先を、`edges` と同じ順に返す遅延イテレータ。並行辺があれば、同じ頂点が複数回現れる。
  ##
  ## `g` が変数なら参照するので、`g` より長く使えない。
  ## `u` が `0 ..< n` の外なら `Defect`。最後まで回して `O(degree(u))`。
  competitionGraphView(g, u, competitionNeighbors)

proc degree*[W](g: Graph[W]; u: int): int {.inline.} =
  ## 頂点 `u` から出ていく辺の数を返す。無向グラフの自己ループは 2 と数える。
  ##
  ## `u` が `0 ..< n` の外なら `Defect`。`O(1)`。
  g.competitionEdges(u).len

proc competitionPathTo*(parent: seq[Option[int]]; target: int): seq[int] =
  ## 根から `target` までの頂点列。探索のモジュールが共用する。
  result = successors(some(target), u => parent[u]).collect
  result.reverse
