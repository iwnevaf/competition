import competition

proc solve(sc: Scanner) =
  let (h, w) = (sc.nextInt, sc.nextInt)
  let board = sc.readSeq(h, s => s.nextString).toGrid
  let g = board.toGraphBy(Dirs.Four, (_, q) => some(ord(board[q] == '#')))
  echo g.zeroOneBfsDistance([0], board.id((h - 1, w - 1))).get

solve(initScanner(stdin.readAll))
