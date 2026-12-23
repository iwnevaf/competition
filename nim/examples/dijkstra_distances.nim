import competition

proc solve(sc: Scanner) =
  let (n, m, k) = (sc.nextInt, sc.nextInt, sc.nextInt)
  let hospitals = sc.ints(k)
  let g = Graph.undirected(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)))
  for d in g.dijkstraDistances(hospitals): stdout.writeLine d.orMinusOne

solve(initScanner(stdin.readAll))
