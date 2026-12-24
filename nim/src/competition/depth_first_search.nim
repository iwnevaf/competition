import competition/lazy_iterator
import competition/graph

type
  Dfs* = object
    ## 深さ優先探索の結果。グラフの頂点を `0 ..< n` とし、親をたどってできる木（DFS 木）と訪問順を表す。`dfs` が返す。
    ##
    ## - 子の結果を親に集める（部分木の大きさ、木 DP）: `postorder` の順に、`v` の値を `parent[v]` に加える。
    ## - 親の結果を子に配る（根からの距離）: `preorder` の順に、`parent[v]` の値から `v` の値を作る。
    ##
    ## ```nim
    ## # 根 0 の木で、部分木の大きさを求める
    ## let g = Graph.undirected(4, [(0, 1), (1, 2), (0, 3)])
    ## let t = g.dfs([0])
    ## var size = @[1, 1, 1, 1]
    ## for v in t.postorder:
    ##   if t.parent[v].isSome:
    ##     size[t.parent[v].get] += size[v]
    ## doAssert size == @[4, 2, 1, 1]
    ## ```
    preorder*: seq[int]
      ## 訪れた頂点を、訪れた順（行きがけ順）に並べた列。親は子より先に来る。
    postorder*: seq[int]
      ## 訪れた頂点を、出ていく辺をすべて見終えた順（帰りがけ順）に並べた列。子は親より先に来る。
    parent*: seq[Option[int]]
      ## 長さ `n`。`parent[v]` は、`v` へ進む直前の頂点。`v` が根か、訪れていなければ `none`。
    parentEdge*: seq[Option[int]]
      ## 長さ `n`。`parentEdge[v]` は、`parent[v]` から `v` へ進んだ辺の添字（`Edge.id`）。`parent[v]` が `none` なら `none`。
    depth*: seq[Option[int]]
      ## 長さ `n`。`depth[v]` は、DFS 木の根から `v` までの辺の本数。訪れていなければ `none`。

proc pathTo*(d: Dfs; v: int): Option[seq[int]] =
  ## DFS 木の根から頂点 `v` までの経路を、両端を含む頂点の列で返す。`v` が根なら `[v]`、訪れていなければ `none`。
  ##
  ## 木では唯一の経路になる。一般のグラフでは最短とは限らない。
  ## `v` が `0 ..< n` の外なら `Defect`。`O(depth[v] + 1)`。
  doAssert v >= 0 and v < d.depth.len, "頂点が範囲外"
  if d.depth[v].isSome: result = some(competitionPathTo(d.parent, v))

proc competitionTraverse[W, R](tree: var Dfs; g: Graph[W]; roots: R): int =
  ## 空の `tree` に探索結果を入れ、調べた隣接リストの要素数を返す。
  mixin iterEach
  let n = g.vertexCount
  tree.parent = newSeq[Option[int]](n)
  tree.parentEdge = newSeq[Option[int]](n)
  tree.depth = newSeq[Option[int]](n)
  var stack: seq[(int, int)]
  for root in roots.iterEach:
    doAssert root >= 0 and root < n, "根が範囲外"
    if tree.depth[root].isSome: continue
    tree.depth[root] = some(0)
    tree.preorder.add int(root)
    stack.add (int(root), 0)
    while stack.len > 0:
      let (u, i) = stack[^1]
      let row = g.edges(u)
      if i == row.len:
        tree.postorder.add u
        stack.setLen(stack.len - 1)
        continue
      inc stack[^1][1]
      inc result
      let v = row[i].to
      if tree.depth[v].isSome: continue
      tree.parent[v] = some(u)
      tree.parentEdge[v] = some(row[i].id)
      tree.depth[v] = some(stack.len)
      tree.preorder.add v
      stack.add (v, 0)

proc dfs*[W, R](g: Graph[W]; roots: R): Dfs =
  ## 根の候補 `roots` を順に見て、未訪問の頂点から深さ優先でたどり、訪問順・親・深さを `Dfs` で返す。
  ##
  ## 頂点 `u` では、出ていく辺を添字の順に見て、未訪問の行き先があればすぐに進む。結果は一意に決まり、辺の重みは使わない。
  ## 単一の根は `[r]`、全頂点を覆うなら `0 ..< n` を渡す。重複しても空でもよい。範囲外の頂点があれば `Defect`。
  ## 再帰しないので、深い木でもスタックがあふれない。
  ## 時間 `O(n + m + k)`、追加のメモリ `O(n)`（`n` は頂点数、`m` は辺の数、`k` は候補の数）。
  ##
  ## ```nim
  ## let g = Graph.undirected(4, [(0, 1), (1, 2), (0, 3)])
  ## let t = g.dfs([0])
  ## doAssert t.preorder == @[0, 1, 2, 3]
  ## doAssert t.postorder == @[2, 1, 3, 0]
  ## doAssert t.depth == @[some(0), some(1), some(2), some(1)]
  ## ```
  mixin iter
  discard result.competitionTraverse(g, iter(roots))
