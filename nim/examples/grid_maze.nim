import competition

proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  let board = sc.readSeq(h, s => s.nextString).toGrid
  let s = board.positions.find(p => board[p] == 'S').get
  let t = board.positions.find(p => board[p] == 'G').get
  let g = board.toGraph(Dirs.Four, c => c != '#')
  echo g.bfsDistance([board.id(s)], board.id(t)).orMinusOne

solve(initScanner(stdin.readAll))
