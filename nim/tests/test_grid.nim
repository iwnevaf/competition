import competition
import graph_model
import std/[deques, hashes, sequtils, strutils]

const
  four = [(-1, 0), (0, 1), (1, 0), (0, -1)]
  eight = [(-1, 0), (-1, 1), (0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1)]
  allDirs = [Dirs.Four, Dirs.Eight]

proc referenceNeighbors(height, width: int; p: Pos; dirs: Dirs): seq[Pos] =
  for (dr, dc) in (if dirs == Dirs.Four: @four else: @eight):
    let (r, c) = (p[0] + dr, p[1] + dc)
    if r in 0 ..< height and c in 0 ..< width: result.add (r, c)

proc referenceBfs(board: Grid[char]; dirs: Dirs; start: Pos): seq[Option[int]] =
  let (h, w) = (board.height, board.width)
  result = newSeq[Option[int]](h * w)
  result[start[0] * w + start[1]] = some(0)
  var queue = [start].toDeque
  while queue.len > 0:
    let p = queue.popFirst
    if board[p] != '.': continue
    for q in referenceNeighbors(h, w, p, dirs):
      let v = q[0] * w + q[1]
      if board[q] == '.' and result[v].isNone:
        result[v] = some(result[p[0] * w + p[1]].get + 1)
        queue.addLast q

proc construction() =
  let e00 = initGrid(0, 0, newSeq[int]())
  let e03 = initGrid(0, 3, newSeq[int]())
  let e30 = initGrid(3, 0, newSeq[int]())
  let g = initGrid(2, 3, @[1, 2, 3, 4, 5, 6])
  proc shape[T](g: Grid[T]): auto = (g.height, g.width, g.len, g.isEmpty)
  check e00.shape == (0, 0, 0, true) and e03.shape == (0, 3, 0, true) and e30.shape == (3, 0, 0, true)
  check g.shape == (2, 3, 6, false) and e03 != e30 and g == initGrid(2, 3, (1 .. 6).toSeq)
  check hash(g) == hash(initGrid(2, 3, (1 .. 6).toSeq))
  for (h, w, n) in [(2, 3, 5), (2, 3, 7), (0, 3, 1), (high(int), 2, 0), (2, high(int), 0), (1 shl 32, 1 shl 32, 0),
      (-1, 0, 0), (0, -1, 0), (-1, -1, 1), (-2, -3, 6)]:
    check raises(initGrid(h, w, newSeq[int](n)))
  check newSeq[seq[int]]().toGrid.shape == (0, 0, 0, true) and newSeq[string]().toGrid.shape == (0, 0, 0, true)
  check @[newSeq[int](), @[], @[]].toGrid.shape == (3, 0, 0, true) and ["", ""].toGrid.shape == (2, 0, 0, true)
  check [[1, 2, 3], [4, 5, 6]].toGrid == g and @[@[1, 2, 3], @[4, 5, 6]].toGrid == g
  check @[1, 2, 3, 4, 5, 6].chunks(3).toGrid == g and (0 ..< 2).iter.map(r => (3 * r + 1 .. 3 * r + 3)).toGrid == g
  check g.rows.toGrid == g
  for bad in [@[@[1, 2, 3], @[4, 5]], @[@[1, 2], @[3, 4, 5]], @[@[], @[1]], @[@[1], @[]]]: check raises(bad.toGrid)
  check raises(["ab", "a"].toGrid)
  let text: Grid[char] = @["ab", "cd"].toGrid
  check text == @[@['a', 'b'], @['c', 'd']].toGrid and text[(1, 0)] == 'c'
  let words: Grid[string] = @[@["ab", "cd"]].toGrid
  check words[(0, 1)] == "cd"
  var calls = 0
  check (0 ..< 3).iter.map(r => (inc calls; "x".repeat(4))).toGrid.shape == (3, 4, 12, false) and calls == 3

proc fromScanner() =
  let sc = initScanner("ab cd 1 2 3 4 ef gh")
  check sc.readSeq(2, s => s.nextString).toGrid == ["ab", "cd"].toGrid
  check sc.readSeq(2, s => s.ints(2)).toGrid == [[1, 2], [3, 4]].toGrid
  check (0 ..< 2).iter.map(_ => sc.chars).toGrid == ["ef", "gh"].toGrid

proc rowsAndPositions() =
  var g = initGrid(2, 3, @[1, 2, 3, 4, 5, 6])
  check g.rows.collect == @[1, 2, 3, 4, 5, 6].chunks(3).collect
  check g.rows.iterLen == 2 and g.rows.map(r => r.sum).collect == @[6, 15]
  check g.rows.rev.map(r => r[^1]).collect == @[6, 3]
  for r in g.rows: check r.len == 3 and r[1] == r[0] + 1
  let tall = initGrid(3, 0, newSeq[int]())
  let wide = initGrid(0, 3, newSeq[int]())
  check tall.rows.iterLen == 3 and tall.rows.map(r => r.len).collect == @[0, 0, 0] and wide.rows.count == 0
  check g.positions.collect == @[(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)]
  check wide.positions.count == 0 and tall.positions.count == 0
  for p in g.positions: g[p] *= 10
  check g == initGrid(2, 3, @[10, 20, 30, 40, 50, 60])
  let text = ["ab", "cd"].toGrid
  check text.rows.map(r => r.collect(string)).collect == @["ab", "cd"]
  let words = @[@["ab", "cd"], @["ef", "gh"]].toGrid
  check words.rows.map(r => r.collect.join("-")).collect == @["ab-cd", "ef-gh"]

proc idAndIndex() =
  var g = initGrid(2, 3, @[10, 20, 30, 40, 50, 60])
  for id in 0 ..< g.len:
    let p = g.pos(id)
    check g.id(p) == id and g[p] == (id + 1) * 10
  g[(1, 2)] = 99
  check g[(1, 2)] == 99
  inc g[(1, 2)]
  swap(g[(0, 0)], g[(1, 2)])
  check g[(0, 0)] == 100 and g[(1, 2)] == 10
  for p in [(2, 0), (0, 3), (-1, 0), (0, -1), (-1, 5), (1, -1), (high(int), 0), (low(int), 0), (0, high(int))]:
    check raises(g.id(p))
    check raises(g[p])
    check raises((g[p] = 0; 0))
    check raises((inc g[p]; 0))
    check raises(g.neighbors(p, Dirs.Four).count)
    check raises(g.neighbors(p, Dirs.Eight).count)
  for id in [6, -1, high(int), low(int)]: check raises(g.pos(id))
  for empty in [initGrid(3, 0, newSeq[int]()), initGrid(0, 3, newSeq[int]())]:
    check raises(empty.id((0, 0)))
    var message = ""
    try: discard empty.pos(0)
    except AssertionDefect as e: message = e.msg
    check "範囲外" in message
  var words = @[@["ab", "cd"]].toGrid
  words[(0, 0)].add "x"
  words[(0, 1)] = "y"
  check words == @[@["abx", "y"]].toGrid

proc neighborCases() =
  var g = initGrid(3, 3, newSeq[int](9))
  for (p, want) in [((0, 0), @[(0, 1), (1, 0)]), ((0, 1), @[(0, 2), (1, 1), (0, 0)]), ((0, 2), @[(1, 2), (0, 1)]),
      ((1, 0), @[(0, 0), (1, 1), (2, 0)]), ((1, 1), @[(0, 1), (1, 2), (2, 1), (1, 0)]),
      ((1, 2), @[(0, 2), (2, 2), (1, 1)]), ((2, 0), @[(1, 0), (2, 1)]), ((2, 1), @[(1, 1), (2, 2), (2, 0)]),
      ((2, 2), @[(1, 2), (2, 1)])]:
    check g.neighbors(p, Dirs.Four).collect == want
  for (p, want) in [((0, 0), @[(0, 1), (1, 1), (1, 0)]), ((0, 1), @[(0, 2), (1, 2), (1, 1), (1, 0), (0, 0)]),
      ((0, 2), @[(1, 2), (1, 1), (0, 1)]), ((1, 0), @[(0, 0), (0, 1), (1, 1), (2, 1), (2, 0)]),
      ((1, 1), @[(0, 1), (0, 2), (1, 2), (2, 2), (2, 1), (2, 0), (1, 0), (0, 0)]),
      ((1, 2), @[(0, 2), (2, 2), (2, 1), (1, 1), (0, 1)]), ((2, 0), @[(1, 0), (1, 1), (2, 1)]),
      ((2, 1), @[(1, 1), (1, 2), (2, 2), (2, 0), (1, 0)]), ((2, 2), @[(1, 2), (2, 1), (1, 1)])]:
    check g.neighbors(p, Dirs.Eight).collect == want
  for dirs in allDirs:
    check initGrid(1, 1, @[0]).neighbors((0, 0), dirs).count == 0
    check initGrid(1, 3, @[0, 0, 0]).neighbors((0, 1), dirs).collect == @[(0, 2), (0, 0)]
    check initGrid(3, 1, @[0, 0, 0]).neighbors((1, 0), dirs).collect == @[(0, 0), (2, 0)]
  for q in g.neighbors((1, 1), Dirs.Four): inc g[q]
  check g == initGrid(3, 3, @[0, 1, 0, 1, 0, 1, 0, 1, 0])

proc graphCases() =
  let board = [[1, 2, 3], [4, 5, 6]].toGrid
  for dirs in allDirs:
    var called, expectedCalls: seq[(Pos, Pos)]
    var expected = newSeq[seq[Edge[int]]](6)
    var id = 0
    for p in board.positions:
      for q in board.neighbors(p, dirs):
        expectedCalls.add (p, q)
        let diff = board[q] - board[p]
        if abs(diff) != 3:
          expected[board.id(p)].add Edge[int](to: board.id(q), weight: diff, id: id)
          inc id
    let g = board.toGraphBy(dirs, (p, q) => (called.add((p, q)); let diff = board[q] - board[p];
      if abs(diff) != 3: some(diff) else: none(int)))
    check called == expectedCalls and g.vertexCount == 6 and g.edgeCount == id and id < called.len
    for u in 0 ..< 6: check g.edges(u) == expected[u]
    check g.edges(0)[0].weight == 1 and g.edges(1).any(e => e.to == 0 and e.weight == -1)
  check initGrid(0, 3, newSeq[int]()).toGraphBy(Dirs.Four, (_, _) => some(())).vertexCount == 0
  check initGrid(3, 0, newSeq[int]()).toGraph(Dirs.Eight, _ => true).vertexCount == 0
  let diag = [".#", "#."].toGrid
  let g4 = diag.toGraph(Dirs.Four, c => c == '.')
  let g8 = diag.toGraph(Dirs.Eight, c => c == '.')
  for u in 0 ..< 4: check g4.degree(u) == 0
  check g8.edges(0) == @[Edge[Unit](to: 3, id: 0)] and g8.edges(3) == @[Edge[Unit](to: 0, id: 1)]
  check g8.degree(1) == 0 and g8.degree(2) == 0
  check g8 == diag.toGraphBy(Dirs.Eight, (p, q) => (if diag[p] == '.' and diag[q] == '.': some(()) else: none(Unit)))
  check g8.bfsDistance([0], 0) == some(0) and g8.bfsDistance([1], 1) == some(0)
  check ["S.", "#G"].toGrid.toGraph(Dirs.Four, c => c != '#').bfsDistance([0], 3) == some(2)
  let heavy = @[@["a", "bb"]].toGrid.toGraphBy(Dirs.Four, (p, q) => some("w" & $p & $q))
  check heavy.edges(0)[0].weight == "w(0, 0)(0, 1)" and heavy.edges(1)[0].weight == "w(0, 1)(0, 0)"
  proc open(c: char): bool = c == '.'
  check diag.toGraph(Dirs.Eight, open) == g8

proc turns() =
  let g = [[1, 2, 3], [4, 5, 6]].toGrid
  check g.transpose == [[1, 4], [2, 5], [3, 6]].toGrid and g.rotateCw == [[4, 1], [5, 2], [6, 3]].toGrid
  let (wide, tall) = (initGrid(0, 3, newSeq[int]()), initGrid(3, 0, newSeq[int]()))
  check wide.transpose == tall and tall.transpose == wide and wide.rotateCw == tall and tall.rotateCw == wide
  let one = initGrid(1, 1, @[42])
  check one.transpose == one and one.rotateCw == one
  check g.transpose.transpose == g and g.rotateCw.rotateCw.rotateCw.rotateCw == g
  check g.rotateCw.rotateCw == initGrid(2, 3, @[6, 5, 4, 3, 2, 1])
  check @[@["ab", "cd"]].toGrid.rotateCw == @[@["ab"], @["cd"]].toGrid

proc borders() =
  check initGrid(0, 0, newSeq[char]()).padded('#') == ["##", "##"].toGrid
  check initGrid(0, 3, newSeq[char]()).padded('#') == ["#####", "#####"].toGrid
  check initGrid(3, 0, newSeq[char]()).padded('#') == newSeqWith(5, "##").toGrid
  let g = [[1, 2, 3], [4, 5, 6]].toGrid
  check g.padded(0) == [[0, 0, 0, 0, 0], [0, 1, 2, 3, 0], [0, 4, 5, 6, 0], [0, 0, 0, 0, 0]].toGrid
  check g.padded(0).unpadded == g and @[@["ab"]].toGrid.padded("x").unpadded == @[@["ab"]].toGrid
  check initGrid(2, 2, @[1, 2, 3, 4]).unpadded == initGrid(0, 0, newSeq[int]())
  check initGrid(2, 5, newSeq[int](10)).unpadded == initGrid(0, 3, newSeq[int]())
  for (h, w) in [(0, 0), (1, 1), (1, 3), (3, 1), (0, 3), (3, 0)]:
    check raises(initGrid(h, w, newSeq[int](h * w)).unpadded)
  for size in [high(int), high(int) - 1, high(int) - 2, high(int) div 2]:
    check raises(initGrid(size, 0, newSeq[char]()).padded('.'))
    check raises(initGrid(0, size, newSeq[char]()).padded('.'))

proc lifetimes() =
  proc make(): Grid[string] = (0 ..< 20).iter.map(r => (0 ..< 5).iter.map(c => "cell " & $(r, c) & " ".repeat(40)).collect).toGrid
  let rows = make().rows
  let noise = newSeqWith(20, make())
  check rows.map(r => r[4].strip).collect == (0 ..< 20).toSeq.mapIt("cell " & $(it, 4)) and noise.len == 20
  check make().rows.map(r => r.map(x => x.len).sum).sum == make().rows.flatMap(r => r.map(x => x.len)).sum
  var total = 0
  for r in make().rows: total += r[0].len
  check total > 0 and make().positions.count == 100 and make().neighbors((0, 0), Dirs.Eight).count == 3
  let g = ["ab", "cd"].toGrid
  check g.toGraph(Dirs.Four, _ => true).neighbors(0).collect == @[1, 2]

proc random() =
  var r = Rng(state: 0x6772_6964_5f74_6573'u64)
  for h in 0 .. 5:
    for w in 0 .. 5:
      for _ in 0 ..< 8:
        let board = initGrid(h, w, newSeqWith(h * w, ".#"[r.next(2)]))
        let nums = initGrid(h, w, newSeqWith(h * w, r.next(100)))
        var starts: seq[Pos]
        if h > 0 and w > 0:
          for _ in 0 ..< 2:
            let row = r.next(h)
            starts.add (row, r.next(w))
        try:
          for i, dirs in allDirs:
            var expected = newSeq[seq[Edge[Unit]]](h * w)
            var id = 0
            for row in 0 ..< h:
              for c in 0 ..< w:
                let near = referenceNeighbors(h, w, (row, c), dirs)
                check board.neighbors((row, c), dirs).collect == near
                for q in near:
                  if board[(row, c)] == '.' and board[q] == '.':
                    expected[row * w + c].add Edge[Unit](to: q[0] * w + q[1], id: id)
                    inc id
            let g = board.toGraph(dirs, c => c == '.')
            check g.vertexCount == h * w and g.edgeCount == id
            for u, row in expected: check g.edges(u) == row
            if starts.len > 0: check g.bfsDistances([board.id(starts[i])]) == referenceBfs(board, dirs, starts[i])
          var turned, rotated = newSeq[int](h * w)
          var framed = newSeqWith((h + 2) * (w + 2), 999)
          for row in 0 ..< h:
            for c in 0 ..< w:
              turned[c * h + row] = nums[(row, c)]
              rotated[c * h + (h - 1 - row)] = nums[(row, c)]
              framed[(row + 1) * (w + 2) + c + 1] = nums[(row, c)]
          check nums.transpose == initGrid(w, h, turned) and nums.rotateCw == initGrid(w, h, rotated)
          check nums.padded(999) == initGrid(h + 2, w + 2, framed) and nums.padded(999).unpadded == nums
          if h >= 2 and w >= 2:
            var inner: seq[int]
            for row in 1 ..< h - 1:
              for c in 1 ..< w - 1: inner.add nums[(row, c)]
            check nums.unpadded == initGrid(h - 2, w - 2, inner)
        except Defect:
          echo "starts=", starts, ", board=", board, ", nums=", nums
          raise

proc hugeEmpty() =
  let tall = initGrid(high(int), 0, newSeq[char]())
  let wide = initGrid(0, high(int), newSeq[char]())
  for (board, swapped) in [(tall, wide), (wide, tall)]:
    check board.positions.count == 0 and board.transpose == swapped and board.rotateCw == swapped
    check board.toGraphBy(Dirs.Eight, (_, _) => some(())).vertexCount == 0
    check board.toGraph(Dirs.Four, _ => true).vertexCount == 0

proc large() =
  const size = 1000
  let board = initGrid(size, size, newSeqWith(size * size, '.'))
  for (dirs, corner) in [(Dirs.Four, 2 * size - 2), (Dirs.Eight, size - 1)]:
    let dist = timed($dirs & " toGraph + bfsDistances", 3):
      let g = board.toGraph(dirs, c => c == '.')
      g.bfsDistances([0])
    check dist[board.id((size - 1, size - 1))] == some(corner)

construction()
fromScanner()
rowsAndPositions()
idAndIndex()
neighborCases()
graphCases()
turns()
borders()
lifetimes()
random()
hugeEmpty()
large()
echo "ok"
