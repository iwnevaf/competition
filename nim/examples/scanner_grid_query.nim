import competition

proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  let grid = sc.readSeq(h, s => s.nextString)
  for _ in 0 ..< sc.nextInt: stdout.writeLine grid[sc.nextInt1][sc.nextInt1]

solve(initScanner(stdin.readAll))
