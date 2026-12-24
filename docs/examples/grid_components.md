# 8 方向で連結な塊の数

自作の例題（問題 ID `grid_components`）

使うモジュール: [グリッド](../modules/grid/README.md)、[DFS](../modules/dfs/README.md)、[Scanner](../modules/scanner/README.md)

## 問題文

縦 $H$ マス、横 $W$ マスの盤面がある。`#` のマスどうしは、上下左右と斜めの 8 方向のどれかで隣り合っていれば、つながっているとみなす。`#` の塊（連結成分）の個数を求めよ。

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

## 考え方

`to_graph(Dirs::Eight, …)` で `#` のマスどうしを結び、`#` のマスを根の候補として [`dfs`](../modules/dfs/README.md) を呼ぶ。1 つの塊からは根がちょうど 1 つ選ばれるので、深さが $0$ の頂点を数えればよい。時間は $O(HW)$ 。

グラフを作らず、`neighbors` と [Union Find](../modules/union-find/README.md) で数えることもできる。

## 実装例

### Rust

[`examples/grid_components.rs`](../../examples/grid_components.rs)

```rust
use competition::{Dirs, Grid, Scanner};

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let (h, _w) = (sc.usize(), sc.usize());
    let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
    let graph = board.to_graph(Dirs::Eight, |&c| c == b'#');
    let tree = graph.dfs(
        board
            .positions()
            .filter(|&p| board[p] == b'#')
            .map(|p| board.id(p)),
    );
    tree.depth
        .iter()
        .filter(|&&d| d == Some(0))
        .count()
        .to_string()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
```

### Nim

[`nim/examples/grid_components.nim`](../../nim/examples/grid_components.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  let board = sc.readSeq(h, s => s.nextString).toGrid
  let g = board.toGraph(Dirs.Eight, c => c == '#')
  let tree = g.dfs(board.positions.filter(p => board[p] == '#').map(p => board.id(p)))
  echo tree.depth.iter.filter(d => d == some(0)).count

solve(initScanner(stdin.readAll))
```

## サンプル

### `diagonal`

斜めだけでつながる（4 方向なら 5）。

入力

[`tests/problems/grid_components/diagonal.in`](../../tests/problems/grid_components/diagonal.in)

```text
3 3
#.#
.#.
#.#
```

出力

[`tests/problems/grid_components/diagonal.out`](../../tests/problems/grid_components/diagonal.out)

```text
1
```

### `full`

全マスが `#`。

入力

[`tests/problems/grid_components/full.in`](../../tests/problems/grid_components/full.in)

```text
2 2
##
##
```

出力

[`tests/problems/grid_components/full.out`](../../tests/problems/grid_components/full.out)

```text
1
```

### `knight_gap`

桂馬の位置は隣接しない。

入力

[`tests/problems/grid_components/knight_gap.in`](../../tests/problems/grid_components/knight_gap.in)

```text
3 3
#..
...
.#.
```

出力

[`tests/problems/grid_components/knight_gap.out`](../../tests/problems/grid_components/knight_gap.out)

```text
2
```

### `none`

`#` なし。

入力

[`tests/problems/grid_components/none.in`](../../tests/problems/grid_components/none.in)

```text
2 2
..
..
```

出力

[`tests/problems/grid_components/none.out`](../../tests/problems/grid_components/none.out)

```text
0
```

### `one_row`

高さ 1 で離れている。

入力

[`tests/problems/grid_components/one_row.in`](../../tests/problems/grid_components/one_row.in)

```text
1 5
#.#.#
```

出力

[`tests/problems/grid_components/one_row.out`](../../tests/problems/grid_components/one_row.out)

```text
3
```

### `ring`

中央が空いた輪。

入力

[`tests/problems/grid_components/ring.in`](../../tests/problems/grid_components/ring.in)

```text
3 3
###
#.#
###
```

出力

[`tests/problems/grid_components/ring.out`](../../tests/problems/grid_components/ring.out)

```text
1
```

### `separated`

1 行空けると離れる。

入力

[`tests/problems/grid_components/separated.in`](../../tests/problems/grid_components/separated.in)

```text
3 4
##..
....
..##
```

出力

[`tests/problems/grid_components/separated.out`](../../tests/problems/grid_components/separated.out)

```text
2
```

### `single`

`1 × 1`。

入力

[`tests/problems/grid_components/single.in`](../../tests/problems/grid_components/single.in)

```text
1 1
#
```

出力

[`tests/problems/grid_components/single.out`](../../tests/problems/grid_components/single.out)

```text
1
```
