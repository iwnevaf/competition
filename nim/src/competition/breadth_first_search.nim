import competition/algebra
import competition/lazy_iterator
import competition/graph

type
  Bfs* = object
    ## 幅優先探索の結果。グラフの頂点を `0 ..< n` とし、各頂点への最短路を 1 本ずつ選んだ木（最短路木）を表す。
    ##
    ## `bfs`・`zeroOneBfs` が返す。距離は `r.dist[v]`、経路は `r.pathTo(v)` で得る。
    ##
    ## ```nim
    ## let g = Graph.undirected(4, [(0, 1), (0, 2)])
    ## let r = g.bfs([0])
    ## doAssert r.dist == @[some(0), some(1), some(1), none(int)]
    ## doAssert r.pathTo(2) == some(@[0, 2])
    ## ```
    dist*: seq[Option[int]]
      ## 長さ `n`。`dist[v]` は、最も近い始点から `v` への距離。到達しなければ `none`。
    parent*: seq[Option[int]]
      ## 長さ `n`。`parent[v]` は、選んだ最短路で `v` の直前に通る頂点。`v` が始点か、到達しなければ `none`。
    parentEdge*: seq[Option[int]]
      ## 長さ `n`。`parentEdge[v]` は、`parent[v]` から `v` への、最短路で使う辺の添字（`Edge.id`）。`parent[v]` が `none` なら `none`。
    order*: seq[int]
      ## 到達した頂点を、距離の昇順に並べた列。親は子より先に来る。
      ##
      ## 同じ距離の頂点は、`bfs` では見つけた順（始点は与えた順）に並び、`zeroOneBfs` では順を決めていない。
  BfsGoal* = object
    ## 1 点 `t` を指定した幅優先探索の結果。始点から `t` への距離 `dist` と、最短路を返す `path` を持つ。
    ##
    ## `bfsTo`・`zeroOneBfsTo` が返す。
    dist*: int
      ## 最も近い始点から `t` への距離。
    target: int
    parent: seq[Option[int]]

proc pathTo*(b: Bfs; v: int): Option[seq[int]] =
  ## 始点から頂点 `v` への最短路を、両端を含む頂点の列で返す。`v` が始点なら `[v]`、到達しなければ `none`。
  ##
  ## `v` が `0 ..< n` の外なら `Defect`。経路の頂点数を `L` として `O(1 + L)`。
  doAssert v >= 0 and v < b.dist.len, "頂点が範囲外"
  if b.dist[v].isSome: result = some(competitionPathTo(b.parent, v))

proc path*(b: BfsGoal): seq[int] =
  ## 始点から `t` への最短路を、両端を含む頂点の列で返す。`t` が始点なら `[t]`。経路の頂点数に比例する時間がかかる。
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
  ## 最も近い始点から各頂点への、辺の本数の最小値（重みは無視する）と最短路を求め、`Bfs` で返す。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
  ## 最短路が複数あれば、始点の順、辺の添字の順に調べて先に見つけたものを選ぶ。
  ## 始点は `0 ..< n` とし、範囲外なら `Defect`。
  ## 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 1), (1, 2)])
  ## let r = g.bfs([0])
  ## doAssert r.dist == @[some(0), some(1), some(2), none(int)]
  ## doAssert r.pathTo(2) == some(@[0, 1, 2])
  ## ```
  mixin iter
  discard result.competitionBfsSearch(g, iter(sources), -1, false, true, true)

proc zeroOneBfs*[W, S](g: Graph[W]; sources: S): Bfs =
  ## 最も近い始点から各頂点への、重みの和の最小値（重みは 0 か 1）と最短路を求め、`Bfs` で返す。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
  ## 最短路が複数あるとき、どれを選ぶかは決めていない。
  ## 始点は `0 ..< n` とし、範囲外なら `Defect`。調べた辺の重みが 0・1 以外でも `Defect`。
  ## 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 2, 1), (0, 1, 0), (1, 2, 0)])
  ## let r = g.zeroOneBfs([0])
  ## doAssert r.dist == @[some(0), some(0), some(0), none(int)]
  ## doAssert r.pathTo(2) == some(@[0, 1, 2])
  ## ```
  mixin iter
  discard result.competitionBfsSearch(g, iter(sources), -1, true, true, true)

proc bfsDistances*[W, S](g: Graph[W]; sources: S): seq[Option[int]] =
  ## 最も近い始点から頂点 `v` への、辺の本数の最小値（重みは無視する）を `v` 番目に持つ、長さ `n` の列を返す。到達しなければ `none`。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が `none` になる。
  ## 始点は `0 ..< n` とし、範囲外なら `Defect`。
  ## 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 1), (1, 2)])
  ## doAssert g.bfsDistances([0]) == @[some(0), some(1), some(2), none(int)]
  ## ```
  mixin iter
  var b: Bfs
  discard b.competitionBfsSearch(g, iter(sources), -1, false, false, false)
  move(b.dist)

proc bfsDistance*[W, S](g: Graph[W]; sources: S; t: int): Option[int] =
  ## 最も近い始点から頂点 `t` への、辺の本数の最小値（重みは無視する）を返す。到達しなければ `none`。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
  ## `t` の距離が決まった時点で探索を終える。
  ## 始点と `t` は `0 ..< n` とし、範囲外なら `Defect`。
  ## 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 1), (1, 2)])
  ## doAssert g.bfsDistance([0], 2) == some(2)
  ## doAssert g.bfsDistance([0], 3) == none(int)
  ## ```
  mixin iter
  competitionBfsDistance(g, iter(sources), t, false)

proc bfsTo*[W, S](g: Graph[W]; sources: S; t: int): Option[BfsGoal] =
  ## 最も近い始点から頂点 `t` への、辺の本数の最小値（重みは無視する）と最短路を求め、`BfsGoal` で返す。到達しなければ `none`。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
  ## `t` の距離が決まった時点で探索を終える。
  ## 最短路が複数あれば、始点の順、辺の添字の順に調べて先に見つけたものを選ぶ。
  ## 始点と `t` は `0 ..< n` とし、範囲外なら `Defect`。
  ## 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 1), (1, 2)])
  ## let r = g.bfsTo([0], 2).get
  ## doAssert r.dist == 2
  ## doAssert r.path == @[0, 1, 2]
  ## ```
  mixin iter
  competitionBfsGoal(g, iter(sources), t, false)

proc zeroOneBfsDistances*[W, S](g: Graph[W]; sources: S): seq[Option[int]] =
  ## 最も近い始点から頂点 `v` への、重みの和の最小値（重みは 0 か 1）を `v` 番目に持つ、長さ `n` の列を返す。到達しなければ `none`。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が `none` になる。
  ## 始点は `0 ..< n` とし、範囲外なら `Defect`。調べた辺の重みが 0・1 以外でも `Defect`。
  ## 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 2, 1), (0, 1, 0), (1, 2, 0)])
  ## doAssert g.zeroOneBfsDistances([0]) == @[some(0), some(0), some(0), none(int)]
  ## ```
  mixin iter
  var b: Bfs
  discard b.competitionBfsSearch(g, iter(sources), -1, true, false, false)
  move(b.dist)

proc zeroOneBfsDistance*[W, S](g: Graph[W]; sources: S; t: int): Option[int] =
  ## 最も近い始点から頂点 `t` への、重みの和の最小値（重みは 0 か 1）を返す。到達しなければ `none`。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
  ## `t` の距離が決まった時点で探索を終える。
  ## 始点と `t` は `0 ..< n` とし、範囲外なら `Defect`。調べた辺の重みが 0・1 以外でも `Defect`。
  ## 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 2, 1), (0, 1, 0), (1, 2, 0)])
  ## doAssert g.zeroOneBfsDistance([0], 2) == some(0)
  ## doAssert g.zeroOneBfsDistance([0], 3) == none(int)
  ## ```
  mixin iter
  competitionBfsDistance(g, iter(sources), t, true)

proc zeroOneBfsTo*[W, S](g: Graph[W]; sources: S; t: int): Option[BfsGoal] =
  ## 最も近い始点から頂点 `t` への、重みの和の最小値（重みは 0 か 1）と最短路を求め、`BfsGoal` で返す。到達しなければ `none`。
  ##
  ## 始点は `[s]` のように列で渡す。複数あれば、すべて距離 0 から同時に始める。重複してもよく、空なら全頂点が未到達になる。
  ## `t` の距離が決まった時点で探索を終える。
  ## 最短路が複数あるとき、どれを選ぶかは決めていない。
  ## 始点と `t` は `0 ..< n` とし、範囲外なら `Defect`。調べた辺の重みが 0・1 以外でも `Defect`。
  ## 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は始点の数）。
  ##
  ## ```nim
  ## let g = Graph.directed(4, [(0, 2, 1), (0, 1, 0), (1, 2, 0)])
  ## let r = g.zeroOneBfsTo([0], 2).get
  ## doAssert r.dist == 0
  ## doAssert r.path == @[0, 1, 2]
  ## ```
  mixin iter
  competitionBfsGoal(g, iter(sources), t, true)
