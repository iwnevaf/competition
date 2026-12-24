import std/heapqueue
import competition/algebra
import competition/lazy_iterator
import competition/graph

type
  Dijkstra*[W] = object
    ## Dijkstra 法の結果。グラフの頂点を `0 ..< n` とし、各頂点への最短路を 1 本ずつ選んだ木（最短路木）を表す。
    ##
    ## `dijkstra` が返す。距離は `r.dist[v]`、経路は `r.pathTo(v)` で得る。
    ##
    ## ```nim
    ## let g = Graph.directed(4, [(0, 1, 5), (0, 2, 1), (2, 1, 2)])
    ## let r = g.dijkstra([0])
    ## doAssert r.dist == @[some(0), some(3), some(1), none(int)]
    ## doAssert r.pathTo(1) == some(@[0, 2, 1])
    ## ```
    dist*: seq[Option[W]]
      ## 長さ `n`。`dist[v]` は、最も近い始点から `v` への重みの和の最小値。到達しないか、型の上限を超えるなら `none`。
    parent*: seq[Option[int]]
      ## 長さ `n`。`parent[v]` は、選んだ最短路で `v` の直前に通る頂点。`v` が始点か、距離がなければ `none`。
    parentEdge*: seq[Option[int]]
      ## 長さ `n`。`parentEdge[v]` は、`parent[v]` から `v` への、最短路で使う辺の添字（`Edge.id`）。`parent[v]` が `none` なら `none`。
    order*: seq[int]
      ## 距離のある頂点を、距離の昇順に並べた列。親は子より先に来る。同じ距離の頂点の順は決めていない。
  DijkstraGoal*[W] = object
    ## 1 点 `t` を指定した Dijkstra 法の結果。始点から `t` への距離 `dist` と、最短路を返す `path` を持つ。
    ##
    ## `dijkstraTo` が返す。
    dist*: W
      ## 最も近い始点から `t` への、重みの和の最小値。
    target: int
    parent: seq[Option[int]]
  CompetitionReach*[W] = object
    ## ヒープの要素。距離だけで比べる。
    dist: W
    v: int

proc `<`*[W](a, b: CompetitionReach[W]): bool {.inline.} =
  ## 距離の比較。
  mixin `<`
  a.dist < b.dist

proc checkedAdd*[T: SomeInteger](a, b: T): Option[T] {.inline.} =
  ## 和 `a + b` を返す。型の範囲に収まらなければ `none`。`O(1)`。
  ##
  ## `dijkstra` が距離の計算に使う。独自の型を重みにするには、`zero`・`<` と、
  ## 0 以上の値どうしの和が型の上限を超えるときだけ `none` を返す `checkedAdd(a, b): Option[T]` を定義する。
  let fits = if b < 0: a >= low(T) - b else: a <= high(T) - b
  if fits: result = some(T(a + b))

proc checkedAdd*[T: SomeFloat](a, b: T): Option[T] {.inline.} =
  ## 0 以上の `a`・`b` の和を返す。有限の値どうしの和が表せる上限を超えたら `none`。`Inf` を含む和は `some(Inf)`。`O(1)`。
  let c = a + b
  if c - c == 0 or a - a != 0 or b - b != 0: result = some(c)

proc pathTo*[W](d: Dijkstra[W]; v: int): Option[seq[int]] =
  ## 始点から頂点 `v` への最短路を、両端を含む頂点の列で返す。`v` が始点なら `[v]`、距離がなければ `none`。
  ##
  ## `v` が `0 ..< n` の外なら `Defect`。経路の頂点数を `L` として `O(1 + L)`。
  doAssert v >= 0 and v < d.dist.len, "頂点が範囲外"
  if d.dist[v].isSome: result = some(competitionPathTo(d.parent, v))

proc path*[W](d: DijkstraGoal[W]): seq[int] =
  ## 始点から `t` への最短路を、両端を含む頂点の列で返す。`t` が始点なら `[t]`。経路の頂点数に比例する時間がかかる。
  competitionPathTo(d.parent, d.target)

proc competitionDijkstraSearch[W, S](r: var Dijkstra[W]; g: Graph[W]; sources: S; target: int;
    keepParent, keepTree: static bool): int =
  ## 空の `r` に探索結果を入れ、ヒープへの追加回数を返す。`target` が負ならすべての頂点を調べる。
  ##
  ## `keepParent`・`keepTree` でない項目は空のままにする。ゴールを指定したとき、ゴール以外の距離は確定していないことがある。
  mixin iterEach, zero, `<`, checkedAdd
  let n = g.vertexCount
  doAssert target < n, "ゴールが範囲外"
  let zeroWeight = zero(W)
  r.dist = newSeq[Option[W]](n)
  when keepParent: r.parent = newSeq[Option[int]](n)
  when keepTree: r.parentEdge = newSeq[Option[int]](n)
  var heap: HeapQueue[CompetitionReach[W]]
  for s in sources.iterEach:
    doAssert s >= 0 and s < n, "始点が範囲外"
    if r.dist[s].isNone:
      r.dist[s] = some(zeroWeight)
      heap.push CompetitionReach[W](dist: zeroWeight, v: int(s))
  result = heap.len
  while heap.len > 0:
    let (d, u) = block:
      let top = heap.pop
      (top.dist, top.v)
    if r.dist[u].get < d: continue
    when keepTree: r.order.add u
    if u == target: break
    for e in g.edges(u):
      when W is SomeFloat: doAssert e.weight >= 0, "辺の重みが負か NaN"
      else: doAssert not (e.weight < zeroWeight), "辺の重みが負"
      let next = checkedAdd(d, e.weight)
      if next.isNone or r.dist[e.to].isSome and not (next.get < r.dist[e.to].get): continue
      r.dist[e.to] = next
      when keepParent: r.parent[e.to] = some(u)
      when keepTree: r.parentEdge[e.to] = some(e.id)
      heap.push CompetitionReach[W](dist: next.get, v: e.to)
      inc result

proc dijkstra*[W, S](g: Graph[W]; sources: S): Dijkstra[W] =
  ## 最も近い始点から各頂点への、重みの和の最小値と最短路を求め、`Dijkstra` で返す。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
  ## 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
  ## 最短路が複数あるとき、どれを選ぶかは決めていない。
  ## 重みは非負とし、調べた辺の重みが負か `NaN` なら `Defect`。始点は `0 ..< n` とし、範囲外でも `Defect`。
  ## 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 1, 5), (0, 2, 1), (2, 1, 2)])
  ## let r = g.dijkstra([0])
  ## doAssert r.dist == @[some(0), some(3), some(1), none(int)]
  ## doAssert r.pathTo(1) == some(@[0, 2, 1])
  ## ```
  mixin iter
  discard result.competitionDijkstraSearch(g, iter(sources), -1, true, true)

proc dijkstraDistances*[W, S](g: Graph[W]; sources: S): seq[Option[W]] =
  ## 最も近い始点から頂点 `v` への、重みの和の最小値を `v` 番目に持つ、長さ `n` の列を返す。距離がなければ `none`。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
  ## 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
  ## 重みは非負とし、調べた辺の重みが負か `NaN` なら `Defect`。始点は `0 ..< n` とし、範囲外でも `Defect`。
  ## 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 1, 5), (0, 2, 1), (2, 1, 2)])
  ## doAssert g.dijkstraDistances([0]) == @[some(0), some(3), some(1), none(int)]
  ## ```
  mixin iter
  var r: Dijkstra[W]
  discard r.competitionDijkstraSearch(g, iter(sources), -1, false, false)
  move(r.dist)

proc dijkstraTo*[W, S](g: Graph[W]; sources: S; t: int): Option[DijkstraGoal[W]] =
  ## 最も近い始点から頂点 `t` への、重みの和の最小値と最短路を求め、`DijkstraGoal` で返す。距離がなければ `none`。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
  ## 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
  ## `t` の距離が決まった時点で探索を終える。
  ## 最短路が複数あるとき、どれを選ぶかは決めていない。
  ## 重みは非負とし、調べた辺の重みが負か `NaN` なら `Defect`。始点と `t` は `0 ..< n` とし、範囲外でも `Defect`。
  ## 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 1, 5), (0, 2, 1), (2, 1, 2)])
  ## let r = g.dijkstraTo([0], 1).get
  ## doAssert r.dist == 3
  ## doAssert r.path == @[0, 2, 1]
  ## ```
  mixin iter
  doAssert t >= 0, "ゴールが範囲外"
  var r: Dijkstra[W]
  discard r.competitionDijkstraSearch(g, iter(sources), t, true, false)
  if r.dist[t].isSome: result = some(DijkstraGoal[W](dist: r.dist[t].get, target: t, parent: move(r.parent)))

proc dijkstraDistance*[W, S](g: Graph[W]; sources: S; t: int): Option[W] =
  ## 最も近い始点から頂点 `t` への、重みの和の最小値を返す。距離がなければ `none`。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複しても空でもよい。
  ## 到達しないときと、最小値が重みの型の上限を超えるときは、距離がないものとする。
  ## `t` の距離が決まった時点で探索を終える。
  ## 重みは非負とし、調べた辺の重みが負か `NaN` なら `Defect`。始点と `t` は `0 ..< n` とし、範囲外でも `Defect`。
  ## 時間 `O(k + (n + m) log(n + m + 2))`、追加のメモリ `O(n + m)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 1, 5), (0, 2, 1), (2, 1, 2)])
  ## doAssert g.dijkstraDistance([0], 1) == some(3)
  ## doAssert g.dijkstraDistance([0], 3) == none(int)
  ## ```
  mixin iter
  doAssert t >= 0, "ゴールが範囲外"
  var r: Dijkstra[W]
  discard r.competitionDijkstraSearch(g, iter(sources), t, false, false)
  r.dist[t]
