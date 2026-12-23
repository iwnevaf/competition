import competition

proc solve(sc: Scanner) =
  let (n, m, s, t) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
  let g = Graph.directed(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)))
  let goal = g.dijkstraTo([s], t)
  if goal.isNone: echo -1
  else:
    let path = goal.get.path
    stdout.writeLine goal.get.dist, " ", path.len - 1
    for e in path.windows(2): stdout.writeLine e[0], " ", e[1]

solve(initScanner(stdin.readAll))
