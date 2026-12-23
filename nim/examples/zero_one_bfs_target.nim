import competition

proc solve(sc: Scanner) =
  let (n, m, s, t) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
  let g = Graph.directed(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)))
  echo g.zeroOneBfsDistance([s], t).orMinusOne

solve(initScanner(stdin.readAll))
