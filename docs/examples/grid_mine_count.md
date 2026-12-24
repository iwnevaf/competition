# 8 近傍の地雷の数

自作の例題（問題 ID `grid_mine_count`）

使うモジュール: [グリッド](../modules/grid/README.md)、[Scanner](../modules/scanner/README.md)、[遅延イテレータ](../modules/lazy-iterator/README.md)（Nim）

## 問題文

縦 $H$ マス、横 $W$ マスの盤面がある。`*` は地雷、`.` は空きマスを表す。空きマスを、周囲 8 マスにある地雷の個数（`0` から `8` の数字）に書き換えた盤面を求めよ。

### 入力

```text
H W
a_{0,0}a_{0,1}…a_{0,W-1}
…
a_{H-1,0}a_{H-1,1}…a_{H-1,W-1}
```

### 出力

書き換えた盤面を $H$ 行で出力する。地雷のマスは `*` のままとする。

### 制約

- $1 \le H, W$
- $H \times W \le 10^6$
- 盤面は `.` と `*` からなる。

## 考え方

各空きマスについて、`neighbors(p, Dirs::Eight)` で得た近傍のうち、地雷のものを数える。グラフにする必要はない。時間は $O(HW)$ 。

`positions` と `neighbors` は盤面を借用しないので、回しながら同じ盤面に書き込める。書き込む数字は `*` と異なるので、後のマスの数え方は変わらない。

## 実装例

### Rust

[`examples/grid_mine_count.rs`](../../examples/grid_mine_count.rs)

```rust
use competition::{Dirs, Grid, Scanner};

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let (h, _w) = (sc.usize(), sc.usize());
    let mut board = Grid::from_rows(sc.vec(h, Scanner::bytes));
    for p in board.positions() {
        if board[p] == b'.' {
            let count = board
                .neighbors(p, Dirs::Eight)
                .filter(|&q| board[q] == b'*')
                .count();
            board[p] = b'0' + count as u8;
        }
    }
    let mut out = String::with_capacity(board.len() + h);
    for row in board.rows() {
        out.push_str(std::str::from_utf8(row).unwrap());
        out.push('\n');
    }
    out
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&input));
}
```

### Nim

[`nim/examples/grid_mine_count.nim`](../../nim/examples/grid_mine_count.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  var board = sc.readSeq(h, s => s.nextString).toGrid
  for p in board.positions:
    if board[p] == '.':
      let count = board.neighbors(p, Dirs.Eight).filter(q => board[q] == '*').count
      board[p] = chr(ord('0') + count)
  for row in board.rows: stdout.writeLine row.collect(string)

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

長方形、角と辺。

入力

[`tests/problems/grid_mine_count/basic.in`](../../tests/problems/grid_mine_count/basic.in)

```text
2 3
.*.
**.
```

出力

[`tests/problems/grid_mine_count/basic.out`](../../tests/problems/grid_mine_count/basic.out)

```text
3*2
**2
```

### `corners`

四隅だけが地雷。

入力

[`tests/problems/grid_mine_count/corners.in`](../../tests/problems/grid_mine_count/corners.in)

```text
3 4
*..*
....
*..*
```

出力

[`tests/problems/grid_mine_count/corners.out`](../../tests/problems/grid_mine_count/corners.out)

```text
*11*
2222
*11*
```

### `eight`

8 近傍がすべて地雷。

入力

[`tests/problems/grid_mine_count/eight.in`](../../tests/problems/grid_mine_count/eight.in)

```text
3 3
***
*.*
***
```

出力

[`tests/problems/grid_mine_count/eight.out`](../../tests/problems/grid_mine_count/eight.out)

```text
***
*8*
***
```

### `no_mine`

地雷なし。

入力

[`tests/problems/grid_mine_count/no_mine.in`](../../tests/problems/grid_mine_count/no_mine.in)

```text
2 2
..
..
```

出力

[`tests/problems/grid_mine_count/no_mine.out`](../../tests/problems/grid_mine_count/no_mine.out)

```text
00
00
```

### `one_column`

幅 1。

入力

[`tests/problems/grid_mine_count/one_column.in`](../../tests/problems/grid_mine_count/one_column.in)

```text
3 1
*
.
*
```

出力

[`tests/problems/grid_mine_count/one_column.out`](../../tests/problems/grid_mine_count/one_column.out)

```text
*
2
*
```

### `one_row`

高さ 1。

入力

[`tests/problems/grid_mine_count/one_row.in`](../../tests/problems/grid_mine_count/one_row.in)

```text
1 4
*..*
```

出力

[`tests/problems/grid_mine_count/one_row.out`](../../tests/problems/grid_mine_count/one_row.out)

```text
*11*
```

### `single_empty`

`1 × 1` の空きマス。

入力

[`tests/problems/grid_mine_count/single_empty.in`](../../tests/problems/grid_mine_count/single_empty.in)

```text
1 1
.
```

出力

[`tests/problems/grid_mine_count/single_empty.out`](../../tests/problems/grid_mine_count/single_empty.out)

```text
0
```

### `single_mine`

`1 × 1` の地雷。

入力

[`tests/problems/grid_mine_count/single_mine.in`](../../tests/problems/grid_mine_count/single_mine.in)

```text
1 1
*
```

出力

[`tests/problems/grid_mine_count/single_mine.out`](../../tests/problems/grid_mine_count/single_mine.out)

```text
*
```
