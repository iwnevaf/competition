import std/heapqueue
import competition/algebra
import competition/lazy_iterator
import competition/graph

type
  Dijkstra*[W] = object
    ## 多始点 Dijkstra 法の結果。`order` 以外の配列の長さは頂点数。
    dist*: seq[Option[W]]
      ## 最も近い始点からの距離。到達不能または型の上限を超えた場合は `none`。
    parent*: seq[Option[int]]
      ## 最短路木の親。始点と距離のない頂点は `none`。
    parentEdge*: seq[Option[int]]
      ## 親からの辺の入力時の添字。親がなければ `none`。
    order*: seq[int]
      ## 距離のある各頂点を確定順に並べた列。同距離の順は不定。
  DijkstraGoal*[W] = object
    ## ゴールまでの最短距離と経路復元用の情報。
    dist*: W
      ## 最も近い始点からゴールまでの距離。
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
  ## 和を返す。型の範囲に収まらなければ `none`。
  ##
  ## `dijkstra` の重みと距離に使う。独自の型では `checkedAdd(a, b): Option[T]` を多重定義し、
  ## 非負値同士の和が型の上限を超えるときだけ `none` を返す。
  let fits = if b < 0: a >= low(T) - b else: a <= high(T) - b
  if fits: result = some(T(a + b))

proc checkedAdd*[T: SomeFloat](a, b: T): Option[T] {.inline.} =
  ## 和を返す。有限の値同士の和が表せる上限を超えたら `none`。`Inf` を含む和は `some(Inf)`。
  let c = a + b
  if c - c == 0 or a - a != 0 or b - b != 0: result = some(c)

proc pathTo*[W](d: Dijkstra[W]; v: int): Option[seq[int]] =
  ## 始点から `v` までの最短路を両端を含む頂点列で返す。始点なら `[v]`。
  ## 距離がなければ `none`、範囲外なら `Defect`。返す頂点数 `k` に対し `O(1 + k)`。
  doAssert v >= 0 and v < d.dist.len, "頂点が範囲外"
  if d.dist[v].isSome: result = some(competitionPathTo(d.parent, v))

proc path*[W](d: DijkstraGoal[W]): seq[int] =
  ## 始点からゴールまでの最短路を両端を含む頂点列で返す。返す頂点数 `k` に対し `O(k)`。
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
  ## 非負重みで、いずれかの始点からの最短距離と最短路木を返す。同距離の経路の選択は不定。
  ##
  ## 重みは `zero(W)`・`<`・`checkedAdd` を持つ型。組み込みの整数と浮動小数で使える。
  ## 始点の列は空でも重複してもよい。到達不能または型の上限超過なら距離は `none`。
  ## 範囲外の始点や走査した負辺で `Defect`。頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対し
  ## 時間 `O(k + (n + m) log(n + m + 2))`、追加領域 `O(n + m)`。
  mixin iter
  discard result.competitionDijkstraSearch(g, iter(sources), -1, true, true)

proc dijkstraDistances*[W, S](g: Graph[W]; sources: S): seq[Option[W]] =
  ## 非負重みで `dijkstra` と同じ全頂点の距離だけを返す。未到達・上限超過は `none`。
  ##
  ## 始点の範囲外・走査した負辺で `Defect`。計算量は `dijkstra` と同じ。
  mixin iter
  var r: Dijkstra[W]
  discard r.competitionDijkstraSearch(g, iter(sources), -1, false, false)
  move(r.dist)

proc dijkstraTo*[W, S](g: Graph[W]; sources: S; t: int): Option[DijkstraGoal[W]] =
  ## 非負重みで `t` までの距離と経路復元用の情報を返し、確定時に終了する。未到達・上限超過は `none`。
  ##
  ## 始点・ゴールの範囲外、走査した負辺で `Defect`。最悪計算量は `dijkstra` と同じ。
  mixin iter
  doAssert t >= 0, "ゴールが範囲外"
  var r: Dijkstra[W]
  discard r.competitionDijkstraSearch(g, iter(sources), t, true, false)
  if r.dist[t].isSome: result = some(DijkstraGoal[W](dist: r.dist[t].get, target: t, parent: move(r.parent)))

proc dijkstraDistance*[W, S](g: Graph[W]; sources: S; t: int): Option[W] =
  ## 非負重みで `t` までの距離だけを返し、確定時に終了する。未到達・上限超過は `none`。
  ##
  ## 始点・ゴールの範囲外、走査した負辺で `Defect`。最悪計算量は `dijkstra` と同じ。
  mixin iter
  doAssert t >= 0, "ゴールが範囲外"
  var r: Dijkstra[W]
  discard r.competitionDijkstraSearch(g, iter(sources), t, false, false)
  r.dist[t]
