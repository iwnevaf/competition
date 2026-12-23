import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, m, directed, k) = (sc.nextInt, sc.nextInt, sc.nextInt == 1, sc.nextInt)
  let roots = sc.ints(k)
  let edges = (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt))
  let g = if directed: Graph.directed(n, edges) else: Graph.undirected(n, edges)
  let tree = g.dfs(roots)
  echo tree.preorder.len
  for order in [tree.preorder, tree.postorder]: echo order.join(" ")
  for values in [tree.parent, tree.parentEdge, tree.depth]:
    echo values.iter.map(v => v.orMinusOne).collect.join(" ")

solve(initScanner(stdin.readAll))
