import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, m, k) = (sc.nextInt, sc.nextInt, sc.nextInt)
  let sources = sc.ints(k)
  let g = Graph.undirected(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt)))
  echo g.bfs(sources).dist.iter.map(d => d.orMinusOne).collect.join(" ")

solve(initScanner(stdin.readAll))
