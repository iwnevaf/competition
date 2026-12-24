# 壁を壊す回数の最小値

自作の例題（問題 ID `grid_wall_break`）

使うモジュール: [グリッド](../modules/grid/README.md)、[0-1 BFS](../modules/bfs/README.md)、[Scanner](../modules/scanner/README.md)

## 問題文

縦 $H$ マス、横 $W$ マスの盤面がある。`.` は通路、`#` は壁を表す。左上のマスから右下のマスまで、上下左右に隣り合うマスへ移動していく。壁のマスには、壊せば入ることができる。壊す回数の最小値を求めよ。

### 入力

```text
H W
a_{0,0}a_{0,1}…a_{0,W-1}
…
a_{H-1,0}a_{H-1,1}…a_{H-1,W-1}
```

### 出力

答えを出力する。

### 制約

- $1 \le H, W$
- $H \times W \le 10^6$
- 盤面は `.` と `#` からなる。
- 左上と右下のマスは `.` である。

## 考え方

壁のマスに入る移動の重みを $1$ 、通路のマスに入る移動の重みを $0$ とすると、重みの和の最小値が答えになる。`to_graph_by` で移動先のマスから重みを決め、0-1 BFS を使う。時間は $O(HW)$ 。

重みの和が最小の経路は、同じ壁のマスに 2 度入らない（戻ってくる分だけ重みが増える）ので、同じ壁を 2 回数えることはない。

## 実装例

### Rust

[`examples/grid_wall_break.rs`](../../examples/grid_wall_break.rs)

```rust
use competition::{Dirs, Grid, Scanner};

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let (h, w) = (sc.usize(), sc.usize());
    let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
    let graph = board.to_graph_by(Dirs::Four, |_, q| Some(u8::from(board[q] == b'#')));
    graph
        .zero_one_bfs_distance([0], board.id((h - 1, w - 1)))
        .unwrap()
        .to_string()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
```

### Nim

[`nim/examples/grid_wall_break.nim`](../../nim/examples/grid_wall_break.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (h, w) = (sc.nextInt, sc.nextInt)
  let board = sc.readSeq(h, s => s.nextString).toGrid
  let g = board.toGraphBy(Dirs.Four, (_, q) => some(ord(board[q] == '#')))
  echo g.zeroOneBfsDistance([0], board.id((h - 1, w - 1))).get

solve(initScanner(stdin.readAll))
```

## サンプル

### `cheaper_route`

壁を 2 つ壊す経路もあるが、1 つで済む経路がある。

入力

[`tests/problems/grid_wall_break/cheaper_route.in`](../../tests/problems/grid_wall_break/cheaper_route.in)

```text
3 5
.##..
...#.
###..
```

出力

[`tests/problems/grid_wall_break/cheaper_route.out`](../../tests/problems/grid_wall_break/cheaper_route.out)

```text
1
```

### `cross`

どの経路も壁を 2 回以上通る。

入力

[`tests/problems/grid_wall_break/cross.in`](../../tests/problems/grid_wall_break/cross.in)

```text
3 3
.#.
###
.#.
```

出力

[`tests/problems/grid_wall_break/cross.out`](../../tests/problems/grid_wall_break/cross.out)

```text
2
```

### `no_wall`

壁を避けられる。

入力

[`tests/problems/grid_wall_break/no_wall.in`](../../tests/problems/grid_wall_break/no_wall.in)

```text
2 3
.#.
...
```

出力

[`tests/problems/grid_wall_break/no_wall.out`](../../tests/problems/grid_wall_break/no_wall.out)

```text
0
```

### `one_row`

高さ 1 で避けられない。

入力

[`tests/problems/grid_wall_break/one_row.in`](../../tests/problems/grid_wall_break/one_row.in)

```text
1 3
.#.
```

出力

[`tests/problems/grid_wall_break/one_row.out`](../../tests/problems/grid_wall_break/one_row.out)

```text
1
```

### `single`

始点と終点が同じ。

入力

[`tests/problems/grid_wall_break/single.in`](../../tests/problems/grid_wall_break/single.in)

```text
1 1
.
```

出力

[`tests/problems/grid_wall_break/single.out`](../../tests/problems/grid_wall_break/single.out)

```text
0
```

### `thick`

壁が厚い。

入力

[`tests/problems/grid_wall_break/thick.in`](../../tests/problems/grid_wall_break/thick.in)

```text
3 3
.##
###
##.
```

出力

[`tests/problems/grid_wall_break/thick.out`](../../tests/problems/grid_wall_break/thick.out)

```text
3
```
