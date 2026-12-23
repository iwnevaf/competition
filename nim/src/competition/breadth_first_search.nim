import competition/algebra
import competition/lazy_iterator
import competition/graph

type
  Bfs* = object
    ## BFS・0-1 BFS の結果。`order` 以外の配列の長さはグラフの頂点数。
    dist*: seq[Option[int]]
      ## 最も近い始点からの距離。到達しない頂点は `none`。
    parent*: seq[Option[int]]
      ## 最短路木の親。始点と到達しない頂点は `none`。
    parentEdge*: seq[Option[int]]
      ## 親からの辺の入力時の添字（`Edge.id`）。親がなければ `none`。
    order*: seq[int]
      ## 到達した各頂点を距離の確定順に並べた列。距離は広義単調増加。
  BfsGoal* = object
    ## ゴールまでの探索結果。距離と経路復元に必要な親だけを保持する。
    dist*: int
      ## 最も近い始点からゴールまでの距離。
    target: int
    parent: seq[Option[int]]

proc pathTo*(b: Bfs; v: int): Option[seq[int]] =
  ## 始点から `v` への最短路を両端を含む頂点列で返す。
  ## 始点なら `[v]`、到達しないなら `none`。範囲外なら `Defect`。
  ## 時間計算量は経路の頂点数を `k` として `O(k + 1)`。
  doAssert v >= 0 and v < b.dist.len, "頂点が範囲外"
  if b.dist[v].isSome: result = some(competitionPathTo(b.parent, v))

proc path*(b: BfsGoal): seq[int] =
  ## 始点からゴールまでの両端を含む最短路。ゴールが始点ならゴールだけを返す。
  ## 時間と追加領域は経路の頂点数に比例する。
  competitionPathTo(b.parent, b.target)

proc competitionCostsOne[W](w: W): bool {.inline.} =
  mixin zero, one, `==`
  if w == zero(W): false
  else:
    doAssert w == one(W), "辺の重みが 0・1 以外"
    true

proc competitionBfsSearch[W, S](b: var Bfs; g: Graph[W]; sources: S; target: int;
    weighted, keepParent, keepTree: static bool): int =
  ## 空の `b` に探索結果を入れ、キューへの追加回数を返す。`target` が負ならすべての頂点を調べる。
  ##
  ## 距離 `d` の頂点を `current`、`d + 1` の頂点を `later` に入れ、`d` を 1 ずつ増やす。
  ## 後から距離が縮んだ頂点の古い要素は、取り出したときに読み飛ばす。
  ## `keepParent`・`keepTree` でない項目は空のままにする。ゴールを指定したとき、ゴール以外の距離は確定していないことがある。
  mixin iterEach
  let n = g.vertexCount
  doAssert target < n, "ゴールが範囲外"
  b.dist = newSeq[Option[int]](n)
  when keepParent: b.parent = newSeq[Option[int]](n)
  when keepTree: b.parentEdge = newSeq[Option[int]](n)
  var current, later: seq[int]
  for s in sources.iterEach:
    doAssert s >= 0 and s < n, "始点が範囲外"
    if b.dist[s].isNone:
      b.dist[s] = some(0)
      current.add int(s)
  result = current.len
  var d = 0
  while current.len > 0:
    var head = 0
    while head < current.len:
      let u = current[head]
      inc head
      if b.dist[u].get != d: continue
      if u == target: return
      when keepTree: b.order.add u
      for e in g.edges(u):
        let v = e.to
        let one = when weighted: competitionCostsOne(e.weight) else: true
        let next = d + ord(one)
        if b.dist[v].isSome and b.dist[v].get <= next: continue
        b.dist[v] = some(next)
        when keepParent: b.parent[v] = some(u)
        when keepTree: b.parentEdge[v] = some(e.id)
        if one: later.add v
        else: current.add v
        inc result
    swap(current, later)
    later.setLen(0)
    inc d

proc competitionBfsGoal[W, S](g: Graph[W]; sources: S; t: int; weighted: static bool): Option[BfsGoal] =
  doAssert t >= 0, "ゴールが範囲外"
  var b: Bfs
  discard b.competitionBfsSearch(g, sources, t, weighted, true, false)
  if b.dist[t].isSome: result = some(BfsGoal(dist: b.dist[t].get, target: t, parent: move(b.parent)))

proc competitionBfsDistance[W, S](g: Graph[W]; sources: S; t: int; weighted: static bool): Option[int] =
  doAssert t >= 0, "ゴールが範囲外"
  var b: Bfs
  discard b.competitionBfsSearch(g, sources, t, weighted, false, false)
  b.dist[t]

proc bfs*[W, S](g: Graph[W]; sources: S): Bfs =
  ## 辺の重みを無視し、いずれかの始点からの最小辺数と最短路木を返す。
  ##
  ## 同じ距離の候補は始点の順、次に各頂点の辺の入力順で探索して先に見つけたものを選ぶ。
  ## 始点の列は空でも重複してもよい。範囲外の始点があれば `Defect`。
  ## 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間計算量は `O(n + m + k)`。
  mixin iter
  discard result.competitionBfsSearch(g, iter(sources), -1, false, true, true)

proc zeroOneBfs*[W, S](g: Graph[W]; sources: S): Bfs =
  ## 重みが 0 か 1 のグラフで、いずれかの始点からの最小重み和と最短路木を返す。
  ##
  ## 同じ距離の候補の選び方は不定。始点の列は空でも重複してもよい。
  ## 範囲外の始点があるか、到達した頂点から出る辺の重みが 0・1 以外なら `Defect`。
  ## 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間計算量は `O(n + m + k)`。
  mixin iter
  discard result.competitionBfsSearch(g, iter(sources), -1, true, true, true)

proc bfsDistances*[W, S](g: Graph[W]; sources: S): seq[Option[int]] =
  ## 重みを無視し、最も近い始点からの最小辺数を各頂点について返す。未到達は `none`。
  ##
  ## 始点の列は空でも重複してもよい。範囲外の始点があれば `Defect`。
  ## 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
  mixin iter
  var b: Bfs
  discard b.competitionBfsSearch(g, iter(sources), -1, false, false, false)
  move(b.dist)

proc bfsDistance*[W, S](g: Graph[W]; sources: S; t: int): Option[int] =
  ## 重みを無視し、最も近い始点からの最小辺数をゴール `t` について返す。未到達は `none`。
  ##
  ## `t` の確定直後に出辺を調べずに終了する。
  ## 始点の列は空でも重複してもよい。始点または `t` が範囲外なら `Defect`。
  ## 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
  mixin iter
  competitionBfsDistance(g, iter(sources), t, false)

proc bfsTo*[W, S](g: Graph[W]; sources: S; t: int): Option[BfsGoal] =
  ## 重みを無視し、最も近い始点からの最小辺数とゴール `t` までの経路復元用の情報を返す。未到達は `none`。
  ##
  ## 同距離では始点順・辺の入力順に従う。`t` の確定直後に出辺を調べずに終了する。
  ## 始点の列は空でも重複してもよい。始点または `t` が範囲外なら `Defect`。
  ## 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
  mixin iter
  competitionBfsGoal(g, iter(sources), t, false)

proc zeroOneBfsDistances*[W, S](g: Graph[W]; sources: S): seq[Option[int]] =
  ## 最も近い始点からの重み 0・1 の最小和を各頂点について返す。未到達は `none`。
  ##
  ## 走査した辺の重みが 0・1 以外なら `Defect`。
  ## 始点の列は空でも重複してもよい。範囲外の始点があれば `Defect`。
  ## 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
  mixin iter
  var b: Bfs
  discard b.competitionBfsSearch(g, iter(sources), -1, true, false, false)
  move(b.dist)

proc zeroOneBfsDistance*[W, S](g: Graph[W]; sources: S; t: int): Option[int] =
  ## 最も近い始点からの重み 0・1 の最小和をゴール `t` について返す。未到達は `none`。
  ##
  ## 走査した辺の重みが 0・1 以外なら `Defect`。`t` の確定直後に出辺を調べずに終了する。
  ## 始点の列は空でも重複してもよい。始点または `t` が範囲外なら `Defect`。
  ## 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
  mixin iter
  competitionBfsDistance(g, iter(sources), t, true)

proc zeroOneBfsTo*[W, S](g: Graph[W]; sources: S; t: int): Option[BfsGoal] =
  ## 最も近い始点からの重み 0・1 の最小和とゴール `t` までの経路復元用の情報を返す。未到達は `none`。
  ##
  ## 同距離の最短路の選び方は不定。走査した辺の重みが 0・1 以外なら `Defect`。
  ## `t` の確定直後に出辺を調べずに終了する。
  ## 始点の列は空でも重複してもよい。始点または `t` が範囲外なら `Defect`。
  ## 頂点数 `n`、辺数 `m`、重複込みの始点数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
  mixin iter
  competitionBfsGoal(g, iter(sources), t, true)
