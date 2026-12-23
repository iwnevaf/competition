import competition/lazy_iterator
import competition/graph

type
  Dfs* = object
    ## 深さ優先探索の結果。親・親への辺・深さの配列の長さはグラフの頂点数。
    preorder*: seq[int]
      ## 到達した各頂点を初めて訪れた順（行きがけ順）。
    postorder*: seq[int]
      ## 到達した各頂点の子をすべて訪れ終えた順（帰りがけ順）。
    parent*: seq[Option[int]]
      ## DFS 木の親。根と到達しない頂点は `none`。
    parentEdge*: seq[Option[int]]
      ## 親からの辺の入力時の添字（`Edge.id`）。親がなければ `none`。
    depth*: seq[Option[int]]
      ## DFS 木の根からの辺の本数。到達しない頂点は `none`。

proc pathTo*(d: Dfs; v: int): Option[seq[int]] =
  ## DFS 木の根から `v` までの経路を両端を含む頂点列で返す。
  ## 根なら `[v]`、未到達なら `none`。範囲外なら `Defect`。
  ## 到達時は `O(depth[v] + 1)`、未到達なら `O(1)`。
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
  ## `roots` を順に見て、未訪問ならその頂点を根に深さ優先探索する。
  ##
  ## 各頂点の辺を入力順にたどる再帰版と同じ訪問順・親を返す。再帰はしない。辺の重みは使わない。
  ## 根の候補は空でも重複してもよい。範囲外の頂点があれば `Defect`。
  ## 頂点数 `n`、辺数 `m`、重複込みの候補数 `k` に対して時間 `O(n + m + k)`、追加領域 `O(n)`。
  mixin iter
  discard result.competitionTraverse(g, iter(roots))
