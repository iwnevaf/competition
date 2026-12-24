# 盤面への照会

自作の例題（問題 ID `scanner_grid_query`）

使うモジュール: [Scanner](../modules/scanner/README.md)

## 問題文

縦 $H$ マス、横 $W$ マスの盤面があり、各マスには `.` か `#` が書かれている。 $Q$ 個の質問に答えよ。 $i$ 番目の質問では、上から $r_i$ 行目、左から $c_i$ 列目のマスに書かれた文字を答える。行と列は $1$ から数える。

### 制約

- $1 \le H, W \le 2000$
- $1 \le Q \le 2 \times 10^5$
- $1 \le r_i \le H$
- $1 \le c_i \le W$

### 入力

```text
H W
a_{1,1}a_{1,2}…a_{1,W}
…
a_{H,1}a_{H,2}…a_{H,W}
Q
r_1 c_1
…
r_Q c_Q
```

### 出力

質問ごとに、答えを 1 行に出力する。

## 考え方

盤面の各行を 1 つのトークンとして読む。1 始まりの番号は、`usize1`・`nextInt1` で読むと 0 始まりに直るので、そのまま添字に使える。

`Grid` を使う場合は、[迷路の最短手数](grid_maze.md)のように読む。

## 実装例

### Rust

[`examples/scanner_grid_query.rs`](../../examples/scanner_grid_query.rs)

```rust
use competition::Scanner;

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let h = sc.usize();
    sc.usize(); // W は使わない
    let grid = sc.vec(h, Scanner::chars);
    let mut out = String::new();
    for _ in 0..sc.usize() {
        out.push(grid[sc.usize1()][sc.usize1()]);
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

[`nim/examples/scanner_grid_query.nim`](../../nim/examples/scanner_grid_query.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  let grid = sc.readSeq(h, s => s.nextString)
  for _ in 0 ..< sc.nextInt: stdout.writeLine grid[sc.nextInt1][sc.nextInt1]

solve(initScanner(stdin.readAll))
```

## サンプル

`crlf` は、`basic` と同じ内容で改行を `\r\n` にしたものである。文書では区別できないので、ファイル（[入力](../../tests/problems/scanner_grid_query/crlf.in)・[出力](../../tests/problems/scanner_grid_query/crlf.out)）だけを示す。

### `basic`

`2 3`<br>`.#.`<br>`##.`<br>`3`<br>`1 1`<br>`1 2`<br>`2 3`。

入力

[`tests/problems/scanner_grid_query/basic.in`](../../tests/problems/scanner_grid_query/basic.in)

```text
2 3
.#.
##.
3
1 1
1 2
2 3
```

出力

[`tests/problems/scanner_grid_query/basic.out`](../../tests/problems/scanner_grid_query/basic.out)

```text
.
#
.
```

### `corners`

`3 4`<br>`#...`<br>`....`<br>`...#`<br>`4`<br>`1 1`<br>`1 4`<br>`3 1`<br>`3 4`。

入力

[`tests/problems/scanner_grid_query/corners.in`](../../tests/problems/scanner_grid_query/corners.in)

```text
3 4
#...
....
...#
4
1 1
1 4
3 1
3 4
```

出力

[`tests/problems/scanner_grid_query/corners.out`](../../tests/problems/scanner_grid_query/corners.out)

```text
#
.
.
#
```

### `messy_whitespace`

`basic` と同じ内容を、余分な空白・タブ・空行を混ぜて並べたもの（末尾に改行なし）。

入力

[`tests/problems/scanner_grid_query/messy_whitespace.in`](../../tests/problems/scanner_grid_query/messy_whitespace.in)

```text
  2 3 

	.#.
  ##.  
3 1 1	1 2

2	3
```

出力

[`tests/problems/scanner_grid_query/messy_whitespace.out`](../../tests/problems/scanner_grid_query/messy_whitespace.out)

```text
.
#
.
```

### `one_cell`

`1 1`<br>`#`<br>`1`<br>`1 1`。

入力

[`tests/problems/scanner_grid_query/one_cell.in`](../../tests/problems/scanner_grid_query/one_cell.in)

```text
1 1
#
1
1 1
```

出力

[`tests/problems/scanner_grid_query/one_cell.out`](../../tests/problems/scanner_grid_query/one_cell.out)

```text
#
```

### `one_column`

`4 1`<br>`.`<br>`#`<br>`.`<br>`#`<br>`2`<br>`4 1`<br>`1 1`。

入力

[`tests/problems/scanner_grid_query/one_column.in`](../../tests/problems/scanner_grid_query/one_column.in)

```text
4 1
.
#
.
#
2
4 1
1 1
```

出力

[`tests/problems/scanner_grid_query/one_column.out`](../../tests/problems/scanner_grid_query/one_column.out)

```text
#
.
```

### `one_row`

`1 5`<br>`.#..#`<br>`2`<br>`1 2`<br>`1 5`。

入力

[`tests/problems/scanner_grid_query/one_row.in`](../../tests/problems/scanner_grid_query/one_row.in)

```text
1 5
.#..#
2
1 2
1 5
```

出力

[`tests/problems/scanner_grid_query/one_row.out`](../../tests/problems/scanner_grid_query/one_row.out)

```text
#
#
```

### `repeated`

`1 2`<br>`#.`<br>`3`<br>`1 1`<br>`1 1`<br>`1 2`。

入力

[`tests/problems/scanner_grid_query/repeated.in`](../../tests/problems/scanner_grid_query/repeated.in)

```text
1 2
#.
3
1 1
1 1
1 2
```

出力

[`tests/problems/scanner_grid_query/repeated.out`](../../tests/problems/scanner_grid_query/repeated.out)

```text
#
#
.
```
