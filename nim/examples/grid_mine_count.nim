import competition

proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  var board = sc.readSeq(h, s => s.nextString).toGrid
  for p in board.positions:
    if board[p] == '.':
      let count = board.neighbors(p, Dirs.Eight).filter(q => board[q] == '*').count
      board[p] = chr(ord('0') + count)
  for row in board.rows: stdout.writeLine row.collect(string)

solve(initScanner(stdin.readAll))
