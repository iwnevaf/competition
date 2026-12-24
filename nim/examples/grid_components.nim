import competition

proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  let board = sc.readSeq(h, s => s.nextString).toGrid
  let g = board.toGraph(Dirs.Eight, c => c == '#')
  let tree = g.dfs(board.positions.filter(p => board[p] == '#').map(p => board.id(p)))
  echo tree.depth.iter.filter(d => d == some(0)).count

solve(initScanner(stdin.readAll))
