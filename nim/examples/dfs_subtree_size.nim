import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, root) = (sc.nextInt, sc.nextInt)
  let tree = Graph.undirected(n, (1 ..< n).iter.map(_ => (sc.nextInt, sc.nextInt))).dfs([root])
  var size = repeat(1).take(n).collect
  for v in tree.postorder:
    if tree.parent[v].isSome: size[tree.parent[v].get] += size[v]
  echo size.join(" ")

solve(initScanner(stdin.readAll))
