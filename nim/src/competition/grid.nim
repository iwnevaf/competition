import competition/lambda
import competition/lazy_iterator
import competition/graph

type
  Pos* = (int, int)
    ## マスの座標 `(行, 列)`。左上を `(0, 0)` とし、行は下へ、列は右へ増える。
  Dirs* {.pure.} = enum
    ## 隣り合うマスの種類。`neighbors`・`toGraph`・`toGraphBy` に渡す。
    ##
    ## `Dirs.Four` は上下左右の 4 マスで、上・右・下・左の順。
    ## `Dirs.Eight` は斜めも含む 8 マスで、上・右上・右・右下・下・左下・左・左上の順。
    Four, Eight
  Grid*[T] = object
    ## 高さ `height`・幅 `width` の長方形の盤面。マス `(r, c)` の値を `g[(r, c)]` で読み書きする（0 始まり）。
    ##
    ## マスの番号は、左上から 1 行ずつ数えた `r * width + c`。グラフに変換したときの頂点番号になる。
    ##
    ## - 作る: `rows.toGrid`（行の列）・`initGrid(h, w, cells)`（1 本の列）
    ## - 調べる: `height`・`width`・`len`・`id`・`pos`
    ## - 列挙する: `positions`・`rows`・`neighbors`
    ## - グラフにする: `toGraph`・`toGraphBy`
    ## - 変形する: `transpose`・`rotateCw`・`padded`・`unpadded`
    ##
    ## ```nim
    ## # 入力からは sc.readSeq(h, s => s.nextString).toGrid と作る
    ## let g = @["..#", "#.."].toGrid
    ## doAssert g[(0, 2)] == '#'
    ##
    ## # `#` 以外を通る、左上から右下までの最短手数
    ## let graph = g.toGraph(Dirs.Four, c => c != '#')
    ## doAssert graph.bfsDistance([g.id((0, 0))], g.id((1, 2))) == some(3)
    ## ```
    height, width: int
    cells: seq[T]

const competitionDeltas: array[8, (int, int)] =
  [(-1, 0), (-1, 1), (0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1)]

proc initGrid*[T](height, width: int; cells: sink seq[T]): Grid[T] =
  ## 高さ `height`、幅 `width` と、左上から 1 行ずつ並べた値の列 `cells` から盤面を作る。`(r, c)` の値は `cells[r * width + c]` になる。
  ##
  ## `cells` の長さが `height * width` と異なるか、高さか幅が負か、積が `int` に収まらなければ `Defect`。高さか幅が 0 でもよい。`O(1)`。
  doAssert height >= 0 and width >= 0, "高さか幅が負"
  doAssert width == 0 or height <= high(int) div width, "高さと幅の積が int に収まらない"
  doAssert cells.len == height * width, "要素数が高さと幅の積と一致しない"
  Grid[T](height: height, width: width, cells: cells)

proc toGrid*[R](rows: R): auto =
  ## 行の列から盤面を作る。`(r, c)` の値は、`r` 番目の行の `c` 番目の要素になる。行は `seq[T]` や文字列など。
  ##
  ## 幅は最初の行の長さとし、長さの異なる行があれば `Defect`。行がなければ `0 × 0`。
  ## マスの個数を `n` として `O(height + n)`。
  ##
  ## ```nim
  ## let sc = initScanner("ab\ncd")
  ## let g = sc.readSeq(2, s => s.nextString).toGrid
  ## doAssert g[(1, 0)] == 'c'
  ## ```
  mixin iter, iterEach
  type Row = IterItem(typeof(iter(rows)))
  type T = IterItem(typeof(iter(competitionArgOf(Row))))
  var g: Grid[T]
  for row in iter(rows).iterEach:
    let before = g.cells.len
    for x in iter(row).iterEach: g.cells.add x
    let length = g.cells.len - before
    if g.height == 0: g.width = length
    doAssert length == g.width, $g.height & " 行目の長さが先頭の行と一致しない"
    inc g.height
  g

proc height*[T](g: Grid[T]): int {.inline.} =
  ## 高さ（行の数）を返す。`O(1)`。
  g.height

proc width*[T](g: Grid[T]): int {.inline.} =
  ## 幅（列の数）を返す。`O(1)`。
  g.width

proc len*[T](g: Grid[T]): int {.inline.} =
  ## マスの個数 `height * width` を返す。`O(1)`。
  g.cells.len

proc isEmpty*[T](g: Grid[T]): bool {.inline.} =
  ## マスの個数が 0 かを返す。`O(1)`。
  g.cells.len == 0

proc id*[T](g: Grid[T]; p: Pos): int {.inline.} =
  ## マス `(r, c)` の番号 `r * width + c` を返す。グラフに変換したときの頂点番号になる。
  ##
  ## 範囲外なら `Defect`。`O(1)`。
  let (r, c) = p
  doAssert r >= 0 and r < g.height and c >= 0 and c < g.width, "座標が範囲外"
  r * g.width + c

proc pos*[T](g: Grid[T]; id: int): Pos {.inline.} =
  ## 番号 `id` のマスの座標 `(r, c)` を返す。`id` の逆。
  ##
  ## `0 ..< g.len` の外なら `Defect`。`O(1)`。
  doAssert id >= 0 and id < g.cells.len, "番号が範囲外"
  (id div g.width, id mod g.width)

proc `[]`*[T](g: Grid[T]; p: Pos): lent T {.inline.} =
  ## マス `p = (r, c)` の値を返す。`g[(r, c)]` と書く。範囲外なら `Defect`。`O(1)`。
  g.cells[g.id(p)]

proc `[]`*[T](g: var Grid[T]; p: Pos): var T {.inline.} =
  ## マス `p = (r, c)` の値を書き換えられる形で返す。`g[(r, c)] += 1` のように使う。範囲外なら `Defect`。`O(1)`。
  g.cells[g.id(p)]

proc `[]=`*[T](g: var Grid[T]; p: Pos; x: sink T) {.inline.} =
  ## マス `p = (r, c)` の値を `x` にする。`g[(r, c)] = x` と書く。範囲外なら `Defect`。`O(1)`。
  let i = g.id(p)
  g.cells[i] = x

proc positions*[T](g: Grid[T]): auto {.inline.} =
  ## すべてのマスの座標 `(r, c)` を、番号 `r * width + c` の昇順に返す遅延イテレータ。
  ##
  ## 盤面を参照しないので、回しながら `g[p] = x` と書き換えられる。全体で `O(n)`（`n` はマスの個数）。
  ##
  ## ```nim
  ## let g = @[@[1, 2], @[3, 4]].toGrid
  ## doAssert g.positions.find(p => g[p] == 3) == some((1, 0))
  ## ```
  let width = g.width
  (0 ..< g.cells.len).iter.map(i => (i div width, i mod width))

proc competitionRows[T](g: Grid[T]): auto {.inline.} =
  ## `rows` の本体。`g` を参照する。
  let width = g.width
  let cells = cast[ptr UncheckedArray[T]](if g.cells.len > 0: addr g.cells[0] else: nil)
  (0 ..< g.height).iter.map(r => toOpenArray(cells, r * width, r * width + width - 1).iter)

template rows*[T](g: Grid[T]): untyped =
  ## 各行を、長さ `width` の読み取り専用のビューとして、上から順に `height` 個返す遅延イテレータ。
  ##
  ## ビューは盤面を参照するので、盤面より長く使えない。全体で `O(height)`。
  ##
  ## ```nim
  ## let g = @["ab", "cd"].toGrid
  ## doAssert g.rows.map(row => row.collect(string)).collect == @["ab", "cd"]
  ## ```
  iterFrom(g, competitionRows)

proc neighbors*[T](g: Grid[T]; p: Pos; dirs: Dirs): auto {.inline.} =
  ## マス `p` に隣り合うマスの座標のうち、盤面にあるものを返す遅延イテレータ。
  ##
  ## `Dirs.Four` は上・右・下・左、`Dirs.Eight` は上・右上・右・右下・下・左下・左・左上の順。
  ## 盤面を参照しない。`p` が範囲外なら `Defect`。全体で `O(1)`。
  ##
  ## ```nim
  ## let g = @[@[1, 2], @[3, 4]].toGrid
  ## doAssert g.neighbors((0, 0), Dirs.Four).collect == @[(0, 1), (1, 0)]
  ## ```
  discard g.id(p)
  let (height, width) = (g.height, g.width)
  let (r, c) = p
  let step = if dirs == Dirs.Four: 2 else: 1
  (0 ..< 8 div step).iter
    .map(i => (r + competitionDeltas[i * step][0], c + competitionDeltas[i * step][1]))
    .filter((r, c) => r >= 0 and r < height and c >= 0 and c < width)

proc competitionToGraphBy[T, F](g: Grid[T]; dirs: Dirs; edge: F): auto =
  ## `toGraphBy` の本体。辺が始点の昇順に並ぶので、並べ替えずにグラフを作る。
  type W = typeof(competitionArgOf(F.U).get)
  var start = newSeqOfCap[int](g.cells.len + 1)
  var adj = newSeqOfCap[Edge[W]](g.cells.len * (if dirs == Dirs.Four: 4 else: 8))
  start.add 0
  for p in g.positions:
    for q in g.neighbors(p, dirs):
      let w = edge.call(p, q)
      if w.isSome: adj.add competitionEdgeOf(q[0] * g.width + q[1], adj.len, w.get)
    start.add adj.len
  competitionGraphOf(start, adj)

template toGraphBy*[T](g: Grid[T]; dirs: Dirs; edge: untyped): untyped =
  ## マスを頂点とする有向グラフを返す。隣り合うマス `p`・`q` について、`edge(p, q)` が `some(w)` のとき、`p` から `q` への重み `w` の辺を張る。
  ##
  ## マス `p` の頂点番号は `g.id(p)`、頂点数は `g.len`。両方の向きを別々に調べる。
  ## `edge` は、`p` を番号の昇順に、`q` を `neighbors(p, dirs)` の順に見て、1 回ずつ呼ぶ。辺の添字は加えた順に付く。
  ## 辺の領域は、壁があっても 1 マスあたり 4 本（`Dirs.Eight` では 8 本）分を確保する。
  ## 時間・メモリとも `O(n)`（`edge` が `O(1)` のとき）。
  ##
  ## ```nim
  ## # 壁 `#` に入る移動の重みを 1 とする
  ## let g = @[".#."].toGrid
  ## let graph = g.toGraphBy(Dirs.Four, (_, q) => some(ord(g[q] == '#')))
  ## doAssert graph.zeroOneBfsDistance([g.id((0, 0))], g.id((0, 2))) == some(1)
  ## ```
  competitionToGraphBy(g, dirs, lam(edge, Pos, Pos))

proc competitionToGraph[T, F](g: Grid[T]; dirs: Dirs; passable: F): Graph[Unit] =
  ## `toGraph` の本体。
  g.toGraphBy(dirs, (p, q) => (if passable.call(g[p]) and passable.call(g[q]): some(()) else: none(Unit)))

template toGraph*[T](g: Grid[T]; dirs: Dirs; passable: untyped): untyped =
  ## マスを頂点とする重みなしの有向グラフを返す。隣り合うマス `p`・`q` のうち、`passable` が両方の値で `true` のものに、`p` から `q` への辺を張る。
  ##
  ## マス `p` の頂点番号は `g.id(p)`、頂点数は `g.len`。通れないマスは、辺のない頂点になる。
  ## `passable` は、同じマスに対していつも同じ結果を返すこと。
  ## 辺の領域は、壁があっても 1 マスあたり 4 本（`Dirs.Eight` では 8 本）分を確保する。
  ## 時間・メモリとも `O(n)`（`passable` が `O(1)` のとき）。
  ##
  ## ```nim
  ## let g = @["..#", "#.."].toGrid
  ## let graph = g.toGraph(Dirs.Four, c => c != '#')
  ## doAssert graph.bfsDistance([g.id((0, 0))], g.id((1, 2))) == some(3)
  ## ```
  competitionToGraph(g, dirs, lam(passable, T))

proc transpose*[T](g: Grid[T]): Grid[T] =
  ## 行と列を入れ替えた、高さ `width`・幅 `height` の盤面を返す。元の `(r, c)` の値は `(c, r)` に移る。`O(n)`。
  let (height, width) = (g.height, g.width)
  initGrid(width, height,
    (0 ..< g.cells.len).iter.map(i => g.cells[i mod height * width + i div height]).collect)

proc rotateCw*[T](g: Grid[T]): Grid[T] =
  ## 時計回りに 90 度回した、高さ `width`・幅 `height` の盤面を返す。元の `(r, c)` の値は `(c, height - 1 - r)` に移る。`O(n)`。
  ##
  ## 180 度の回転は 2 回、反時計回りの回転は 3 回使う。
  ##
  ## ```nim
  ## let g = @[@[1, 2, 3], @[4, 5, 6]].toGrid
  ## let r = g.rotateCw
  ## doAssert (r.height, r.width) == (3, 2)
  ## doAssert r[(0, 0)] == 4
  ## ```
  let (height, width) = (g.height, g.width)
  initGrid(width, height,
    (0 ..< g.cells.len).iter.map(i => g.cells[(height - 1 - i mod height) * width + i div height]).collect)

proc padded*[T](g: Grid[T]; border: T): Grid[T] =
  ## 周りに厚さ 1 の枠を加えた、高さ `height + 2`・幅 `width + 2` の盤面を返す。元の `(r, c)` の値は `(r + 1, c + 1)` に移り、枠の値は `border` になる。
  ##
  ## 大きさが `int` に収まらなければ `Defect`。返す盤面のマス数に比例する時間がかかる。
  doAssert g.height <= high(int) - 2 and g.width <= high(int) - 2, "出力の高さか幅が int に収まらない"
  let (height, width) = (g.height + 2, g.width + 2)
  doAssert height <= high(int) div width, "出力のマス数が int に収まらない"
  var cells = newSeqOfCap[T](height * width)
  for r in 0 ..< height:
    for c in 0 ..< width:
      if r == 0 or r == height - 1 or c == 0 or c == width - 1: cells.add border
      else: cells.add g[(r - 1, c - 1)]
  initGrid(height, width, cells)

proc unpadded*[T](g: Grid[T]): Grid[T] =
  ## 周りの 1 マスずつを除いた、高さ `height - 2`・幅 `width - 2` の盤面を返す。元の `(r, c)` の値は `(r - 1, c - 1)` に移り、外周の値は捨てる。
  ##
  ## 高さか幅が 2 未満なら `Defect`。返す盤面のマス数に比例する時間がかかる。
  doAssert g.height >= 2 and g.width >= 2, "高さか幅が 2 未満"
  let (height, width) = (g.height - 2, g.width - 2)
  initGrid(height, width,
    (0 ..< height * width).iter.map(i => g[(i div width + 1, i mod width + 1)]).collect)
