import competition
import std/strutils

proc solve(sc: Scanner) =
  let n = sc.nextInt
  let edges = (1 ..< n).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)).collect
  let g = Graph.undirected(n, edges)
  proc farthest(root: int): (int, int, Dfs) =
    let tree = g.dfs([root])
    var distance = newSeq[int](n)
    for v in tree.preorder.iter.skip(1):
      distance[v] = distance[tree.parent[v].get] + edges[tree.parentEdge[v].get][2]
    let v = (0 ..< n).iter.maxByKey(v => distance[v]).get
    (distance[v], v, tree)
  let (_, x, _) = farthest(0)
  let (length, y, tree) = farthest(x)
  let path = tree.pathTo(y).get
  echo length, " ", path.len
  echo path.join(" ")

solve(initScanner(stdin.readAll))
