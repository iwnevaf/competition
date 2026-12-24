# 囲まれた空きマスの数

自作の例題（問題 ID `grid_enclosed`）

使うモジュール: [グリッド](../modules/grid/README.md)、[BFS](../modules/bfs/README.md)、[Scanner](../modules/scanner/README.md)

## 問題文

縦 $H$ マス、横 $W$ マスの盤面がある。`.` は空きマス、`#` は壁を表す。盤面の外側は、すべて空きマスとみなす。盤面の空きマスのうち、上下左右に隣り合う空きマスをたどって外側へ出られないものの個数を求めよ。

### 制約

- $1 \le H, W$
- $H \times W \le 10^6$
- 盤面は `.` と `#` からなる。

### 入力

```text
H W
a_{0,0}a_{0,1}…a_{0,W-1}
…
a_{H-1,0}a_{H-1,1}…a_{H-1,W-1}
```

### 出力

答えを出力する。

## 考え方

`padded` で、盤面の周りに空きマスの枠を加える。枠のマスは互いにつながっているので、枠の左上（番号 $0$ ）から BFS をすれば、外側から到達できる空きマスがすべて求まる。距離のない空きマスを数えればよい。時間は $O(HW)$ 。

## 実装例

### Rust

[`examples/grid_enclosed.rs`](../../examples/grid_enclosed.rs)

```rust
use competition::{Dirs, Grid, Scanner};

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let (h, _w) = (sc.usize(), sc.usize());
    let board = Grid::from_rows(sc.vec(h, Scanner::bytes)).padded(b'.');
    let dist = board
        .to_graph(Dirs::Four, |&c| c == b'.')
        .bfs_distances([0]);
    board
        .positions()
        .filter(|&p| board[p] == b'.' && dist[board.id(p)].is_none())
        .count()
        .to_string()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
```

### Nim

[`nim/examples/grid_enclosed.nim`](../../nim/examples/grid_enclosed.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  let board = sc.readSeq(h, s => s.nextString).toGrid.padded('.')
  let dist = board.toGraph(Dirs.Four, c => c == '.').bfsDistances([0])
  echo board.positions.filter(p => board[p] == '.' and dist[board.id(p)].isNone).count

solve(initScanner(stdin.readAll))
```

## サンプル

### `diagonal_leak`

外と斜めでしか接しない。

入力

[`tests/problems/grid_enclosed/diagonal_leak.in`](../../tests/problems/grid_enclosed/diagonal_leak.in)

```text
3 3
##.
#.#
###
```

出力

[`tests/problems/grid_enclosed/diagonal_leak.out`](../../tests/problems/grid_enclosed/diagonal_leak.out)

```text
1
```

### `diamond`

角が空いていても、斜めでは外に出られない。

入力

[`tests/problems/grid_enclosed/diamond.in`](../../tests/problems/grid_enclosed/diamond.in)

```text
4 4
.##.
#..#
#..#
.##.
```

出力

[`tests/problems/grid_enclosed/diamond.out`](../../tests/problems/grid_enclosed/diamond.out)

```text
4
```

### `full`

空きマスなし。

入力

[`tests/problems/grid_enclosed/full.in`](../../tests/problems/grid_enclosed/full.in)

```text
2 2
##
##
```

出力

[`tests/problems/grid_enclosed/full.out`](../../tests/problems/grid_enclosed/full.out)

```text
0
```

### `leak`

端の空きマスから外へ出られる。

入力

[`tests/problems/grid_enclosed/leak.in`](../../tests/problems/grid_enclosed/leak.in)

```text
3 4
####
#..#
##.#
```

出力

[`tests/problems/grid_enclosed/leak.out`](../../tests/problems/grid_enclosed/leak.out)

```text
0
```

### `single`

`1 × 1` の空きマス（端は外とつながる）。

入力

[`tests/problems/grid_enclosed/single.in`](../../tests/problems/grid_enclosed/single.in)

```text
1 1
.
```

出力

[`tests/problems/grid_enclosed/single.out`](../../tests/problems/grid_enclosed/single.out)

```text
0
```

### `single_hole`

中央の 1 マス。

入力

[`tests/problems/grid_enclosed/single_hole.in`](../../tests/problems/grid_enclosed/single_hole.in)

```text
3 3
###
#.#
###
```

出力

[`tests/problems/grid_enclosed/single_hole.out`](../../tests/problems/grid_enclosed/single_hole.out)

```text
1
```

### `two_holes`

離れた穴が 2 つ。

入力

[`tests/problems/grid_enclosed/two_holes.in`](../../tests/problems/grid_enclosed/two_holes.in)

```text
3 5
#####
#.#.#
#####
```

出力

[`tests/problems/grid_enclosed/two_holes.out`](../../tests/problems/grid_enclosed/two_holes.out)

```text
2
```
