# 盤面の回転

自作の例題（問題 ID `grid_rotate`）

使うモジュール: [グリッド](../modules/grid/README.md)、[Scanner](../modules/scanner/README.md)

## 問題文

縦 $H$ マス、横 $W$ マスの盤面を、時計回りに 90 度回す操作を $K$ 回行った盤面を求めよ。

### 制約

- $1 \le H, W$
- $H \times W \le 10^6$
- $0 \le K \le 3$
- 盤面は英小文字からなる。

### 入力

```text
H W K
a_{0,0}a_{0,1}…a_{0,W-1}
…
a_{H-1,0}a_{H-1,1}…a_{H-1,W-1}
```

### 出力

回した盤面を出力する。行の数は、 $K$ が偶数なら $H$ 、奇数なら $W$ になる。

## 考え方

`rotate_cw` を $K$ 回呼び、`rows` で 1 行ずつ出力する。縦と横の長さは `Grid` が入れ替える。時間は $O(KHW)$ 。

## 実装例

### Rust

[`examples/grid_rotate.rs`](../../examples/grid_rotate.rs)

```rust
use competition::{Grid, Scanner};

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let (h, _w, k) = (sc.usize(), sc.usize(), sc.usize());
    let mut board = Grid::from_rows(sc.vec(h, Scanner::chars));
    for _ in 0..k {
        board = board.rotate_cw();
    }
    let mut out = String::with_capacity(board.len() + board.height());
    for row in board.rows() {
        out.extend(row.iter().copied());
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

[`nim/examples/grid_rotate.nim`](../../nim/examples/grid_rotate.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (h, _, k) = (sc.nextInt, sc.nextInt, sc.nextInt)
  var board = sc.readSeq(h, s => s.nextString).toGrid
  for _ in 0 ..< k: board = board.rotateCw
  for row in board.rows: stdout.writeLine row.collect(string)

solve(initScanner(stdin.readAll))
```

## サンプル

### `column_to_row`

幅 1 が高さ 1 になる。

入力

[`tests/problems/grid_rotate/column_to_row.in`](../../tests/problems/grid_rotate/column_to_row.in)

```text
3 1 1
a
b
c
```

出力

[`tests/problems/grid_rotate/column_to_row.out`](../../tests/problems/grid_rotate/column_to_row.out)

```text
cba
```

### `once`

長方形を 1 回。

入力

[`tests/problems/grid_rotate/once.in`](../../tests/problems/grid_rotate/once.in)

```text
2 3 1
abc
def
```

出力

[`tests/problems/grid_rotate/once.out`](../../tests/problems/grid_rotate/once.out)

```text
da
eb
fc
```

### `row_to_column`

高さ 1 が幅 1 になる。

入力

[`tests/problems/grid_rotate/row_to_column.in`](../../tests/problems/grid_rotate/row_to_column.in)

```text
1 3 1
abc
```

出力

[`tests/problems/grid_rotate/row_to_column.out`](../../tests/problems/grid_rotate/row_to_column.out)

```text
a
b
c
```

### `single`

`1 × 1`。

入力

[`tests/problems/grid_rotate/single.in`](../../tests/problems/grid_rotate/single.in)

```text
1 1 3
a
```

出力

[`tests/problems/grid_rotate/single.out`](../../tests/problems/grid_rotate/single.out)

```text
a
```

### `square`

正方形。

入力

[`tests/problems/grid_rotate/square.in`](../../tests/problems/grid_rotate/square.in)

```text
3 3 1
abc
def
ghi
```

出力

[`tests/problems/grid_rotate/square.out`](../../tests/problems/grid_rotate/square.out)

```text
gda
heb
ifc
```

### `three`

左に 90 度と同じ。

入力

[`tests/problems/grid_rotate/three.in`](../../tests/problems/grid_rotate/three.in)

```text
2 3 3
abc
def
```

出力

[`tests/problems/grid_rotate/three.out`](../../tests/problems/grid_rotate/three.out)

```text
cf
be
ad
```

### `twice`

180 度。

入力

[`tests/problems/grid_rotate/twice.in`](../../tests/problems/grid_rotate/twice.in)

```text
2 3 2
abc
def
```

出力

[`tests/problems/grid_rotate/twice.out`](../../tests/problems/grid_rotate/twice.out)

```text
fed
cba
```

### `zero`

0 回。

入力

[`tests/problems/grid_rotate/zero.in`](../../tests/problems/grid_rotate/zero.in)

```text
2 3 0
abc
def
```

出力

[`tests/problems/grid_rotate/zero.out`](../../tests/problems/grid_rotate/zero.out)

```text
abc
def
```
