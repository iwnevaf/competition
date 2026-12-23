import competition
import std/deques

proc solve(sc: Scanner) =
  let (n, m) = (sc.nextInt, sc.nextInt)
  let g = Graph.undirected(n, (0 ..< m).iter.map(_ => (sc.nextInt1, sc.nextInt1)))
  var dist = newSeq[int](n)
  for d in dist.mitems: d = -1
  dist[0] = 0
  var queue = [0].toDeque
  while queue.len > 0:
    let u = queue.popFirst
    for v in g.neighbors(u):
      if dist[v] == -1:
        dist[v] = dist[u] + 1
        queue.addLast v
  for d in dist: stdout.writeLine d

solve(initScanner(stdin.readAll))
