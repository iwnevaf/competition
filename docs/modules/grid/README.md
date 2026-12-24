# グリッド（Grid）

長方形の盤面を 1 つの値として持ち、マスを `(行, 列)` で読み書きする。近傍の列挙、回転、外周の追加、[グラフ](../graph/README.md)への変換ができる。

**使い分け:** 盤面の値を読み書きするだけなら、`Vec<Vec<T>>`・`seq[string]` で足りる。迷路の最短手数や塊の数のように探索が必要なら、`to_graph` でグラフに変換し、[BFS・0-1 BFS](../bfs/README.md)・[DFS](../dfs/README.md)・[Dijkstra 法](../dijkstra/README.md)に渡す。長方形の区間の和を求める二次元累積和は、まだない。

- ソース: [Rust](../../../src/grid.rs) · [Nim](../../../nim/src/competition/grid.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [迷路の最短手数](../../examples/grid_maze.md) | `positions`・`id`・`to_graph` |
| [8 近傍の地雷の数](../../examples/grid_mine_count.md) | `neighbors`・`rows` |
| [盤面の回転](../../examples/grid_rotate.md) | `rotate_cw`・`rows` |
| [8 方向で連結な塊の数](../../examples/grid_components.md) | `to_graph`・`id` |
| [壁を壊す回数の最小値](../../examples/grid_wall_break.md) | `to_graph_by` |
| [囲まれた空きマスの数](../../examples/grid_enclosed.md) | `padded`・`to_graph` |

```rust
use competition::{Dirs, Grid};

let board = Grid::from_rows(["..#", "#.."].map(str::bytes));
assert_eq!((board.height(), board.width()), (2, 3));
assert_eq!(board[(0, 2)], b'#');
assert_eq!(board.neighbors((0, 0), Dirs::Four).collect::<Vec<_>>(), [(0, 1), (1, 0)]);

// `#` 以外のマスを通る、左上から右下までの最短手数
let g = board.to_graph(Dirs::Four, |&c| c != b'#');
assert_eq!(g.bfs_distance([board.id((0, 0))], board.id((1, 2))), Some(3));
```

```nim
import competition

let board = @["..#", "#.."].toGrid
doAssert (board.height, board.width) == (2, 3)
doAssert board[(0, 2)] == '#'
doAssert board.neighbors((0, 0), Dirs.Four).collect == @[(0, 1), (1, 0)]

# `#` 以外のマスを通る、左上から右下までの最短手数
let g = board.toGraph(Dirs.Four, c => c != '#')
doAssert g.bfsDistance([board.id((0, 0))], board.id((1, 2))) == some(3)
```

## 状態

盤面 `g` は、高さ $h$ 、幅 $w$ と、各マスの値 $a_{r,c}$ （ $0 \le r < h$ 、 $0 \le c < w$ ）を表す。

- マスの座標は、0 始まりの組 $(r, c)$ で書く。 $r$ は上から数えた行、 $c$ は左から数えた列である。型は、Rust では `(usize, usize)`、Nim では `(int, int)`（別名 `Pos`）。
- マスの**番号**を $\mathrm{id}(r, c) = r w + c$ とする。左上から 1 行ずつ、左から右へ数えた順になる。
- マスの個数を $n = hw$ とする。 $h = 0$ や $w = 0$ の盤面も、もう一方の値を保つ。
- 盤面にない座標や番号を渡すと、Rust ではパニックし、Nim では `Defect` になる。

## 構築

| Rust | Nim | 返す盤面 | 計算量 |
|---|---|---|---|
| `Grid::from_rows(rows)` | `rows.toGrid` | `rows` の $r$ 番目の行の $c$ 番目を $a_{r,c}$ とする | $O(h + n)$ |
| `Grid::from_vec(h, w, cells)` | `initGrid(h, w, cells)` | $a_{r,c} = \mathrm{cells}[rw + c]$ | $O(1)$ |

- `from_rows` の幅は、最初の行の長さになる。行がなければ $0 \times 0$ 。
- **前提:** `from_rows` では、すべての行の長さが等しい。`from_vec` では、 $hw$ が `usize`・`int` に収まり、`cells` の長さが $hw$ に等しい。Nim では $h, w$ は負でない。満たさなければ、Rust ではパニックし、Nim では `Defect` になる。
- 入力から作るには、Rust では `Grid::from_rows(sc.vec(h, Scanner::bytes))` と書き、値は `u8`（`b'#'` など）になる。Nim では `sc.readSeq(h, s => s.nextString).toGrid` と書き、値は `char` になる。

```rust
pub struct Grid<T> { /* 非公開 */ }

pub fn from_vec(height: usize, width: usize, cells: Vec<T>) -> Self;
pub fn from_rows<R: IntoIterator<Item = T>>(rows: impl IntoIterator<Item = R>) -> Self;
```

```nim
type Pos* = (int, int)
type Grid*[T] = object
proc initGrid*[T](height, width: int; cells: sink seq[T]): Grid[T]
proc toGrid*[R](rows: R): auto
```

## 大きさと座標

どれも $O(1)$ 。

| 操作 | Rust | Nim | 返す値 |
|---|---|---|---|
| 高さ・幅 | `g.height()`・`g.width()` | `g.height`・`g.width` | $h$ ・ $w$ |
| マスの個数・空か | `g.len()`・`g.is_empty()` | `g.len`・`g.isEmpty` | $n$ ・ $n = 0$ か |
| 座標から番号 | `g.id(p)` | `g.id(p)` | $p = (r, c)$ について $rw + c$ |
| 番号から座標 | `g.pos(id)` | `g.pos(id)` | $\mathrm{id}(r, c) = \mathrm{id}$ となる $(r, c)$ |
| 値を読む | `g[p]` | `g[p]` | $a_{r,c}$ |
| 値を書く | `g[p] = x` | `g[p] = x` | $a_{r,c} \leftarrow x$ とする |

Nim で座標を直接書くときは、`g[(r, c)]`・`g.id((r, c))` と、組の括弧も書く。Rust も同じ。

```rust
pub fn height(&self) -> usize;
pub fn width(&self) -> usize;
pub fn len(&self) -> usize;
pub fn is_empty(&self) -> bool;
pub fn id(&self, (r, c): Pos) -> usize;
pub fn pos(&self, id: usize) -> Pos;
fn index(&self, p: Pos) -> &T;              // g[p]（Index<Pos>）
fn index_mut(&mut self, p: Pos) -> &mut T;  // g[p] = x（IndexMut<Pos>）
```

```nim
proc height*[T](g: Grid[T]): int
proc width*[T](g: Grid[T]): int
proc len*[T](g: Grid[T]): int
proc isEmpty*[T](g: Grid[T]): bool
proc id*[T](g: Grid[T]; p: Pos): int
proc pos*[T](g: Grid[T]; id: int): Pos
proc `[]`*[T](g: Grid[T]; p: Pos): lent T
proc `[]`*[T](g: var Grid[T]; p: Pos): var T
proc `[]=`*[T](g: var Grid[T]; p: Pos; x: sink T)
```

## 列挙

| 操作 | Rust | Nim | 返すもの | 計算量 |
|---|---|---|---|---|
| 全マス | `g.positions()` | `g.positions` | すべての座標を、番号の昇順に | 全体で $O(n)$ |
| 行 | `g.rows()` | `g.rows` | 各行 $(a_{r,0}, \dots, a_{r,w-1})$ を、上から順に | 全体で $O(h)$ |
| 近傍 | `g.neighbors(p, dirs)` | `g.neighbors(p, dirs)` | マス $p$ に隣り合うマスの座標のうち、盤面にあるもの | $O(1)$ |

近傍の種類 `dirs` は次の 2 つで、返す順も決まっている。

| Rust | Nim | 隣り合うマス（返す順） |
|---|---|---|
| `Dirs::Four` | `Dirs.Four` | 上・右・下・左 |
| `Dirs::Eight` | `Dirs.Eight` | 上・右上・右・右下・下・左下・左・左上 |

- 斜めに隣り合うかどうかは座標だけで決まり、間にある縦横のマスの値は調べない。`to_graph` でも同じで、壁の角をすり抜ける辺ができる。
- `positions` と `neighbors` は盤面を参照しないので、回しながら `g[p] = x` と書き換えられる。
- `rows` の行は、Rust では `&[T]`、Nim では読み取り専用のビューで、盤面を参照する。Nim で文字の行を出力するには、`row.collect(string)` で文字列にする。

```rust
pub enum Dirs { Four, Eight }

pub fn positions(&self) -> impl Iterator<Item = Pos> + use<T>;
pub fn rows(&self) -> impl ExactSizeIterator<Item = &[T]> + '_;
pub fn neighbors(&self, p: Pos, dirs: Dirs) -> impl Iterator<Item = Pos> + use<T>;
```

```nim
type Dirs* {.pure.} = enum Four, Eight

proc positions*[T](g: Grid[T]): auto
template rows*[T](g: Grid[T]): untyped
proc neighbors*[T](g: Grid[T]; p: Pos; dirs: Dirs): auto
```

## グラフへの変換

マスを頂点とする[有向グラフ](../graph/README.md)を返す。マス $p$ の頂点番号は $\mathrm{id}(p)$ 、頂点数は $n$ になる。

| Rust | Nim | 辺 |
|---|---|---|
| `g.to_graph(dirs, passable)` | `g.toGraph(dirs, passable)` | 隣り合う $p, q$ のうち、`passable` が $a_p$ と $a_q$ の両方で真のものに、 $p$ から $q$ への重みなしの辺 |
| `g.to_graph_by(dirs, edge)` | `g.toGraphBy(dirs, edge)` | 隣り合う $p, q$ について、`edge(p, q)` が `Some(x)`・`some(x)` のとき、 $p$ から $q$ への重み $x$ の辺 |

- `passable` はマスの値を、`edge` は 2 つの座標を受け取る。隣り合う 2 マスについて、両方の向きを別々に調べる。
- `to_graph` は、通れないマスを、辺のない頂点として残す。始点が通れないマスでも、探索での始点の距離は $0$ になる。
- 探索には `g.id(p)` を渡し、結果の頂点は `g.pos(id)` で座標に戻す。
- `edge` は、 $p$ を番号の昇順に、 $q$ を `neighbors(p, dirs)` の順に見て、それぞれ 1 回ずつ呼ぶ。辺の添字は、加えた順に $0$ から付く。
- **前提:** `passable` は、同じマスに対していつも同じ結果を返す。呼ぶ回数と順は決めていない。
- 時間は $O(n)$ 。 $1000 \times 1000$ の全マスを通れる盤面では、Rust 版で 4 方向が約 100 MiB、8 方向が約 200 MiB のメモリを使う（[計測](internals.md#メモリ量の見積もり)）。Nim 版は、壁の数によらず、1 マスあたり 4 本（8 方向では 8 本）の辺の領域を先に確保する。

```rust
pub fn to_graph(&self, dirs: Dirs, passable: impl Fn(&T) -> bool) -> Graph<()>;
pub fn to_graph_by<W>(&self, dirs: Dirs, edge: impl FnMut(Pos, Pos) -> Option<W>) -> Graph<W>;
```

```nim
template toGraph*[T](g: Grid[T]; dirs: Dirs; passable: untyped): untyped
template toGraphBy*[T](g: Grid[T]; dirs: Dirs; edge: untyped): untyped
```

## 盤面の変形

元の盤面は変えず、新しい盤面を返す。時間は、返す盤面のマス数に比例する（外周の追加・削除では、それに $O(1)$ を加える）。

| 操作 | Rust | Nim | 返す盤面の大きさ | 元の $a_{r,c}$ の行き先 |
|---|---|---|---|---|
| 行と列の入れ替え | `g.transpose()` | `g.transpose` | $w \times h$ | $(c, r)$ |
| 時計回りに 90 度の回転 | `g.rotate_cw()` | `g.rotateCw` | $w \times h$ | $(c, h - 1 - r)$ |
| 外周を加える | `g.padded(x)` | `g.padded(x)` | $(h + 2) \times (w + 2)$ | $(r + 1, c + 1)$ 。加えた外周の値は $x$ |
| 外周を除く | `g.unpadded()` | `g.unpadded` | $(h - 2) \times (w - 2)$ | $(r - 1, c - 1)$ 。外周のマスは捨てる |

- 反時計回りの回転は `rotate_cw` を 3 回、180 度の回転は 2 回使う。
- **前提:** `unpadded` は $h \ge 2$ かつ $w \ge 2$ のときに使える。`padded` は、返す盤面の大きさが `usize`・`int` に収まるときに使える。それ以外なら、Rust ではパニックし、Nim では `Defect` になる。
- **Rust:** 値を複製するので、`T: Clone` が要る。

```rust
// どれも T: Clone
pub fn transpose(&self) -> Self;
pub fn rotate_cw(&self) -> Self;
pub fn padded(&self, border: T) -> Self;
pub fn unpadded(&self) -> Self;
```

```nim
proc transpose*[T](g: Grid[T]): Grid[T]
proc rotateCw*[T](g: Grid[T]): Grid[T]
proc padded*[T](g: Grid[T]; border: T): Grid[T]
proc unpadded*[T](g: Grid[T]): Grid[T]
```

## 自由関数（Rust）

列挙・変換・変形には、同名の自由関数もある。`grid::neighbors(&g, p, Dirs::Four)` のように、`grid::` を付けて呼ぶ。座標の型の別名 `Pos` も `grid::Pos` と書く。Nim では、`g.neighbors(…)` と `neighbors(g, …)` は同じものである。
