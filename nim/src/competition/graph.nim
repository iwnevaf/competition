import std/algorithm
import std/typetraits
import competition/lambda
import competition/lazy_iterator

type
  Unit* = tuple[]
    ## 重みなしの辺の重み。値は `()`。
  Edge*[W] = object
    ## ある頂点から出ていく辺。始点は `edges` の引数で指定する。
    to*: int
      ## 行き先の頂点。
    id*: int
      ## 入力順に 0 から振った添字。無向辺は両方向で同じ値を持つ。
    when W isnot Unit:
      weight*: W
        ## 重み。重みなしのグラフでも `e.weight` と書け、`()` になる。
  Graph*[W] = object
    ## 頂点が `0 ..< n` の、構築後に辺を変更できないグラフ。重みなしは `Graph[Unit]`。
    ##
    ## 辺数を `m` として、重みが別途確保する領域を除くメモリ使用量は `O(n + m)`。
    start: seq[int]
    adj: seq[Edge[W]]
    count: int

proc weight*(e: Edge[Unit]): Unit {.inline.} =
  ## 重みなしの辺の重み `()`。領域は使わない。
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
  ## `n` 頂点の有向グラフを作る。辺は `(u, v)` か `(u, v, w)`。入力の各辺を `u` から `v` への 1 要素として持つ。
  ##
  ## 辺の列は 1 回だけ、先頭から順に回す。端点が `0 ..< n` の外なら `Defect`。
  ## 重みの複製が定数時間なら、辺数を `m` として時間計算量は `O(n + m)`。
  mixin iter
  competitionBuildGraph(n, iter(edges), false)

proc undirected*[E](G: typedesc[Graph]; n: int; edges: E): auto =
  ## `n` 頂点の無向グラフを作る。重みを複製して両方向に同じ添字の辺を持つ。
  ## 自己ループは同じ頂点に 2 要素続けて現れる。
  ##
  ## 辺の列は 1 回だけ、先頭から順に回す。端点が `0 ..< n` の外なら `Defect`。
  ## 重みの複製が定数時間なら、辺数を `m` として時間計算量は `O(n + m)`。
  mixin iter
  competitionBuildGraph(n, iter(edges), true)

proc vertexCount*[W](g: Graph[W]): int {.inline.} =
  ## 頂点数。`var` で宣言しただけのグラフでは 0。時間計算量は `O(1)`。
  max(g.start.len - 1, 0)

proc edgeCount*[W](g: Graph[W]): int {.inline.} =
  ## 入力した辺の数。無向辺も 1 本と数える。時間計算量は `O(1)`。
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
  ## 頂点 `u` から出ていく辺を、入力の添字の昇順で返す遅延イテレータ。並行辺もすべて含む。
  ##
  ## `g` が変数なら `len`・`[]` も使えるビューになり、`g` より長く使えない。
  ## `u` が範囲外なら `Defect`。生成は `O(1)`。
  competitionGraphView(g, u, competitionEdges)

template neighbors*[W](g: Graph[W]; u: int): untyped =
  ## `edges` と同じ順に行き先を返す遅延イテレータ。重複は取り除かない。
  ##
  ## `u` が範囲外なら `Defect`。生成は `O(1)`、全走査は `O(degree(u))`。
  competitionGraphView(g, u, competitionNeighbors)

proc degree*[W](g: Graph[W]; u: int): int {.inline.} =
  ## 頂点 `u` から出ていく辺の数。無向の自己ループは 2 と数える。
  ##
  ## `u` が範囲外なら `Defect`。時間計算量は `O(1)`。
  g.competitionEdges(u).len

proc competitionPathTo*(parent: seq[Option[int]]; target: int): seq[int] =
  ## 根から `target` までの頂点列。探索のモジュールが共用する。
  result = successors(some(target), u => parent[u]).collect
  result.reverse
