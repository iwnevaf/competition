import competition

proc solve(sc: Scanner) =
  let (h, _, k) = (sc.nextInt, sc.nextInt, sc.nextInt)
  var board = sc.readSeq(h, s => s.nextString).toGrid
  for _ in 0 ..< k: board = board.rotateCw
  for row in board.rows: stdout.writeLine row.collect(string)

solve(initScanner(stdin.readAll))
