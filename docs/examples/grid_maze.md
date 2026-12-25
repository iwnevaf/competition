# 迷路の最短手数

自作の例題（問題 ID `grid_maze`）

使うモジュール: [グリッド](../modules/grid/README.md)、[BFS](../modules/bfs/README.md)、[Scanner](../modules/scanner/README.md)、[出力の定型](../modules/output-templates/README.md)

## 問題文

縦 $H$ マス、横 $W$ マスの迷路がある。`S` は始点、`G` は終点、`.` は通路、`#` は壁を表す。上下左右に隣り合う、壁でないマスへの移動を 1 手とする。`S` から `G` までの最小の手数を求めよ。

### 入力

```text
H W
a_{0,0}a_{0,1}…a_{0,W-1}
…
a_{H-1,0}a_{H-1,1}…a_{H-1,W-1}
```

### 出力

答えを出力する。到達できなければ `-1` を出力する。

### 制約

- $1 \le H, W$
- $H \times W \le 10^6$
- 盤面は `S`・`G`・`.`・`#` からなり、`S` と `G` はちょうど 1 つずつある。

## 考え方

盤面を `Grid` にし、壁でないマスどうしを結ぶグラフを `to_graph` で作る。`S` と `G` の座標は `positions` から探し、`id` で頂点番号に直して BFS に渡す。1 点への距離だけが必要なので `bfs_distance` を使う。時間は $O(HW)$ 。

盤面の外に出る移動は `to_graph` が除くので、範囲の判定は書かなくてよい。

## 実装例

### Rust

[`examples/grid_maze.rs`](../../examples/grid_maze.rs)

```rust
use competition::{Dirs, Grid, IndexOrMinusOne, Scanner};

fn solve(sc: &mut Scanner) -> String {
    let (h, _w) = (sc.usize(), sc.usize());
    let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
    let s = board.positions().find(|&p| board[p] == b'S').unwrap();
    let t = board.positions().find(|&p| board[p] == b'G').unwrap();
    let graph = board.to_graph(Dirs::Four, |&c| c != b'#');
    graph
        .bfs_distance([board.id(s)], board.id(t))
        .to_string_or_minus_one()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}
```

### Nim

[`nim/examples/grid_maze.nim`](../../nim/examples/grid_maze.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  let board = sc.readSeq(h, s => s.nextString).toGrid
  let s = board.positions.find(p => board[p] == 'S').get
  let t = board.positions.find(p => board[p] == 'G').get
  let g = board.toGraph(Dirs.Four, c => c != '#')
  echo g.bfsDistance([board.id(s)], board.id(t)).orMinusOne

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

壁を回り込む。

入力

[`tests/problems/grid_maze/basic.in`](../../tests/problems/grid_maze/basic.in)

```text
2 3
S#G
...
```

出力

[`tests/problems/grid_maze/basic.out`](../../tests/problems/grid_maze/basic.out)

```text
4
```

### `adjacent`

隣のマスが終点。

入力

[`tests/problems/grid_maze/adjacent.in`](../../tests/problems/grid_maze/adjacent.in)

```text
1 2
SG
```

出力

[`tests/problems/grid_maze/adjacent.out`](../../tests/problems/grid_maze/adjacent.out)

```text
1
```

### `column_blocked`

幅 1 で途中が壁。

入力

[`tests/problems/grid_maze/column_blocked.in`](../../tests/problems/grid_maze/column_blocked.in)

```text
4 1
S
.
#
G
```

出力

[`tests/problems/grid_maze/column_blocked.out`](../../tests/problems/grid_maze/column_blocked.out)

```text
-1
```

### `detour`

下を回る経路。

入力

[`tests/problems/grid_maze/detour.in`](../../tests/problems/grid_maze/detour.in)

```text
3 4
S#..
.#.#
...G
```

出力

[`tests/problems/grid_maze/detour.out`](../../tests/problems/grid_maze/detour.out)

```text
5
```

### `diagonal_only`

斜めでしか接していない。

入力

[`tests/problems/grid_maze/diagonal_only.in`](../../tests/problems/grid_maze/diagonal_only.in)

```text
2 2
S#
#G
```

出力

[`tests/problems/grid_maze/diagonal_only.out`](../../tests/problems/grid_maze/diagonal_only.out)

```text
-1
```

### `one_column_up`

幅 1、上向きの移動。

入力

[`tests/problems/grid_maze/one_column_up.in`](../../tests/problems/grid_maze/one_column_up.in)

```text
3 1
G
.
S
```

出力

[`tests/problems/grid_maze/one_column_up.out`](../../tests/problems/grid_maze/one_column_up.out)

```text
2
```

### `one_row`

高さ 1。

入力

[`tests/problems/grid_maze/one_row.in`](../../tests/problems/grid_maze/one_row.in)

```text
1 5
S...G
```

出力

[`tests/problems/grid_maze/one_row.out`](../../tests/problems/grid_maze/one_row.out)

```text
4
```

### `spiral`

4 方向すべてを使う長い経路。

入力

[`tests/problems/grid_maze/spiral.in`](../../tests/problems/grid_maze/spiral.in)

```text
5 5
S....
####.
...#.
.#...
G####
```

出力

[`tests/problems/grid_maze/spiral.out`](../../tests/problems/grid_maze/spiral.out)

```text
14
```

### `tie`

同じ長さの経路が複数。

入力

[`tests/problems/grid_maze/tie.in`](../../tests/problems/grid_maze/tie.in)

```text
3 3
S..
...
..G
```

出力

[`tests/problems/grid_maze/tie.out`](../../tests/problems/grid_maze/tie.out)

```text
4
```

### `unreachable`

始点が囲まれている。

入力

[`tests/problems/grid_maze/unreachable.in`](../../tests/problems/grid_maze/unreachable.in)

```text
3 3
S#.
##.
..G
```

出力

[`tests/problems/grid_maze/unreachable.out`](../../tests/problems/grid_maze/unreachable.out)

```text
-1
```
