import competition
import std/[algorithm, strutils]

proc solve(sc: Scanner) =
  let (n, m) = (sc.nextInt, sc.nextInt)
  let g = Graph.undirected(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt)))
  let tree = g.dfs(0 ..< n)
  var components: seq[seq[int]]
  for v in tree.preorder:
    if tree.parent[v].isNone: components.add @[]
    components[^1].add v
  stdout.writeLine components.len
  for c in components: stdout.writeLine c.len, " ", c.sorted.join(" ")

solve(initScanner(stdin.readAll))
