import competition

proc solve(sc: Scanner) =
  let (n, m) = (sc.nextInt, sc.nextInt)
  let g = Graph.undirected(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt)))
  let color = g.dfs(0 ..< n).depth.iter.map(d => d.get mod 2).collect
  echo yesNo((0 ..< n).iter.all(u => g.neighbors(u).all(v => color[u] != color[v])))

solve(initScanner(stdin.readAll))
