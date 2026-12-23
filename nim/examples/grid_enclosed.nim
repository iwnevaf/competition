import competition

proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  let board = sc.readSeq(h, s => s.nextString).toGrid.padded('.')
  let dist = board.toGraph(Dirs.Four, c => c == '.').bfsDistances([0])
  echo board.positions.filter(p => board[p] == '.' and dist[board.id(p)].isNone).count

solve(initScanner(stdin.readAll))
