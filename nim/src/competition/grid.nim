import competition/lambda
import competition/lazy_iterator
import competition/graph

type
  Pos* = (int, int)
    ## マスの座標 `(行, 列)`。0 始まり。
  Dirs* {.pure.} = enum
    ## 近傍の種類。`Four` は上・右・下・左、`Eight` は上・右上・右・右下・下・左下・左・左上の順。
    Four, Eight
  Grid*[T] = object
    ## 高さ `height`・幅 `width` の長方形の盤面。要素を行優先の 1 本の列で持つ。
    height, width: int
    cells: seq[T]

const competitionDeltas: array[8, (int, int)] =
  [(-1, 0), (-1, 1), (0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1)]

proc initGrid*[T](height, width: int; cells: sink seq[T]): Grid[T] =
  ## 行優先の要素列 `cells` から高さ `height`・幅 `width` の盤面を作る。
  ##
  ## `height * width` が `int` に収まらないか、`cells.len` と一致しなければ `Defect`。
  ## `0 × w` や `h × 0` でも与えた高さ・幅を保つ。時間計算量は `O(1)`。
  doAssert height >= 0 and width >= 0, "高さか幅が負"
  doAssert width == 0 or height <= high(int) div width, "高さと幅の積が int に収まらない"
  doAssert cells.len == height * width, "要素数が高さと幅の積と一致しない"
  Grid[T](height: height, width: width, cells: cells)

proc toGrid*[R](rows: R): auto =
  ## 各行を左から並べた列から盤面を作る。行は `seq[T]` や文字列など、`iter` を呼べる値。
  ##
  ## 行が 1 つもなければ `0 × 0`、要素数 0 の行が `h` 個なら `h × 0`。
  ## 要素数が最初の行と異なる行があれば `Defect`。
  ## 要素数 `n`、行数 `height` に対して時間計算量は `O(n + height)`。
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
  ## 盤面の高さ（行数）。時間計算量は `O(1)`。
  g.height

proc width*[T](g: Grid[T]): int {.inline.} =
  ## 盤面の幅（列数）。時間計算量は `O(1)`。
  g.width

proc len*[T](g: Grid[T]): int {.inline.} =
  ## 盤面のマス数 `height * width`。時間計算量は `O(1)`。
  g.cells.len

proc isEmpty*[T](g: Grid[T]): bool {.inline.} =
  ## マス数が 0 か。時間計算量は `O(1)`。
  g.cells.len == 0

proc id*[T](g: Grid[T]; p: Pos): int {.inline.} =
  ## 座標 `p = (r, c)` を行優先の頂点番号 `r * width + c` に変換する。
  ##
  ## 盤外なら `Defect`。時間計算量は `O(1)`。
  let (r, c) = p
  doAssert r >= 0 and r < g.height and c >= 0 and c < g.width, "座標が範囲外"
  r * g.width + c

proc pos*[T](g: Grid[T]; id: int): Pos {.inline.} =
  ## 行優先の頂点番号 `id` を座標 `(r, c)` に変換する。
  ##
  ## `0 ..< len` の外なら `Defect`。時間計算量は `O(1)`。
  doAssert id >= 0 and id < g.cells.len, "番号が範囲外"
  (id div g.width, id mod g.width)

proc `[]`*[T](g: Grid[T]; p: Pos): lent T {.inline.} =
  ## 座標 `p` の要素。盤外なら `Defect`。
  g.cells[g.id(p)]

proc `[]`*[T](g: var Grid[T]; p: Pos): var T {.inline.} =
  ## 座標 `p` の要素を書き換える。盤外なら `Defect`。
  g.cells[g.id(p)]

proc `[]=`*[T](g: var Grid[T]; p: Pos; x: sink T) {.inline.} =
  ## 座標 `p` の要素を `x` にする。盤外なら `Defect`。
  let i = g.id(p)
  g.cells[i] = x

proc positions*[T](g: Grid[T]): auto {.inline.} =
  ## 全マスの座標を行優先（`id` の昇順）に `len` 個返す遅延イテレータ。盤面を参照しない。
  ##
  ## 最後まで回す時間計算量はマス数 `n` に対して `O(n)`。
  let width = g.width
  (0 ..< g.cells.len).iter.map(i => (i div width, i mod width))

proc competitionRows[T](g: Grid[T]): auto {.inline.} =
  ## `rows` の本体。`g` を参照する。
  let width = g.width
  let cells = cast[ptr UncheckedArray[T]](if g.cells.len > 0: addr g.cells[0] else: nil)
  (0 ..< g.height).iter.map(r => toOpenArray(cells, r * width, r * width + width - 1).iter)

template rows*[T](g: Grid[T]): untyped =
  ## 各行を長さ `width` の読み取り専用のビューとして、上から `height` 個返す遅延イテレータ。
  ##
  ## `h × 0` では空のビューを `h` 個返す。ビューは `chunks` の要素と同じもので、盤面より長く使えない。
  ## 最後まで回す時間計算量は `O(height)`。
  iterFrom(g, competitionRows)

proc neighbors*[T](g: Grid[T]; p: Pos; dirs: Dirs): auto {.inline.} =
  ## `p` の近傍のうち盤内にあるマスを返す遅延イテレータ。盤面を参照しない。
  ##
  ## `Dirs.Four` は上・右・下・左、`Dirs.Eight` は上から時計回りの順。
  ## `p` が盤外なら `Defect`。最後まで回す時間計算量は `O(1)`。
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
  ## 盤面を頂点数 `len` の有向グラフに変換する。マス `p` の頂点番号は `id(p)`。
  ##
  ## `positions` の順に `p` を、各 `p` について `neighbors(p, dirs)` の順に `q` を見て、
  ## `edge(p, q)` をこの順にちょうど 1 回ずつ呼ぶ。`some(w)` なら重み `w` の辺を加え、
  ## 辺の添字（`Edge.id`）を加えた順に 0 から振る。
  ## `edge` が `O(1)` なら時間計算量は `O(n)`、追加のメモリは `O(n)`。
  ## 辺の領域は、張られる本数によらず 1 マスあたり 4 本（`Dirs.Eight` では 8 本）分を先に確保する。
  competitionToGraphBy(g, dirs, lam(edge, Pos, Pos))

proc competitionToGraph[T, F](g: Grid[T]; dirs: Dirs; passable: F): Graph[Unit] =
  ## `toGraph` の本体。
  g.toGraphBy(dirs, (p, q) => (if passable.call(g[p]) and passable.call(g[q]): some(()) else: none(Unit)))

template toGraph*[T](g: Grid[T]; dirs: Dirs; passable: untyped): untyped =
  ## 両端が通行可能な隣接にだけ重みなしの有向辺を張る。通行できないマスは孤立頂点になる。
  ##
  ## `passable` は同じマスに対して常に同じ結果を返すことを前提とする。
  ## `passable` が `O(1)` なら時間計算量は `O(n)`、追加のメモリは `O(n)`（`toGraphBy` と同じ）。
  competitionToGraph(g, dirs, lam(passable, T))

proc transpose*[T](g: Grid[T]): Grid[T] =
  ## 行と列を入れ替えた `width × height` の盤面を返す。元の `(r, c)` を `(c, r)` に置く。
  ##
  ## 要素の複製を `O(1)` として時間計算量は `O(n)`、追加のメモリは `n` 要素。
  let (height, width) = (g.height, g.width)
  initGrid(width, height,
    (0 ..< g.cells.len).iter.map(i => g.cells[i mod height * width + i div height]).collect)

proc rotateCw*[T](g: Grid[T]): Grid[T] =
  ## 時計回りに 90 度回した `width × height` の盤面を返す。元の `(r, c)` を `(c, height - 1 - r)` に置く。
  ##
  ## 要素の複製を `O(1)` として時間計算量は `O(n)`、追加のメモリは `n` 要素。
  let (height, width) = (g.height, g.width)
  initGrid(width, height,
    (0 ..< g.cells.len).iter.map(i => g.cells[(height - 1 - i mod height) * width + i div height]).collect)

proc padded*[T](g: Grid[T]; border: T): Grid[T] =
  ## 全周に厚さ 1 の枠 `border` を加えた `(height + 2) × (width + 2)` の盤面を返す。
  ##
  ## 元の `(r, c)` を `(r + 1, c + 1)` に置き、枠は `border` の複製で埋める。
  ## 出力の高さ・幅・面積が `int` に収まらなければ `Defect`。
  ## 出力の要素数 `n'` に対して時間計算量は `O(n' + 1)`、追加のメモリは `n'` 要素。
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
  ## 値を検査せずに全周を 1 マスずつ除いた `(height - 2) × (width - 2)` の盤面を返す。
  ##
  ## 高さか幅が 2 未満なら `Defect`。
  ## 出力の要素数 `n'` に対して時間計算量は `O(n' + 1)`、追加のメモリは `n'` 要素。
  doAssert g.height >= 2 and g.width >= 2, "高さか幅が 2 未満"
  let (height, width) = (g.height - 2, g.width - 2)
  initGrid(height, width,
    (0 ..< height * width).iter.map(i => g[(i div width + 1, i mod width + 1)]).collect)
