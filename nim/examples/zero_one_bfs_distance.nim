import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, m, directed, s) = (sc.nextInt, sc.nextInt, sc.nextInt == 1, sc.nextInt)
  let edges = (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt))
  let g = if directed: Graph.directed(n, edges) else: Graph.undirected(n, edges)
  echo g.zeroOneBfs([s]).dist.iter.map(d => d.orMinusOne).collect.join(" ")

solve(initScanner(stdin.readAll))
