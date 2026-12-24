# DFS の訪問順

自作の例題（問題 ID `dfs_order`）

使うモジュール: [DFS](../modules/dfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点 $M$ 辺のグラフと、根の候補の列 $r_0, \dots, r_{K-1}$ がある。頂点には $0$ から $N - 1$ の番号が付いている。

根の候補を順に見て、まだ訪れていなければ、それを根として深さ優先探索をする。各頂点では、そこから出ていく辺を入力の順に見て、行き先をまだ訪れていなければ、すぐにその頂点へ進む。訪れた頂点の行きがけ順と帰りがけ順、各頂点の親、親からの辺の番号、深さを求めよ。

グラフの種類は $D$ で表す。 $D = 0$ なら無向、 $D = 1$ なら $u_i$ から $v_i$ への有向とする。辺の番号は入力の順に $0$ から付ける。

### 制約

- $1 \le N \le 5 \cdot 10^5$
- $0 \le M \le 5 \cdot 10^5$
- $0 \le K \le 5 \cdot 10^5$
- $D \in \{0, 1\}$
- $0 \le r_i, u_i, v_i < N$
- 根の候補は重複することがある。
- 自己ループと並行辺を含むことがある。

### 入力

```text
N M D K
r_0 … r_{K-1}
u_0 v_0
…
u_{M-1} v_{M-1}
```

### 出力

次の 6 行を出力する。2 行目以降の値は空白区切りとする。

1. 訪れた頂点の個数
2. 訪れた頂点の行きがけ順
3. 訪れた頂点の帰りがけ順
4. 頂点 $0, 1, \dots, N - 1$ の親
5. 頂点 $0, 1, \dots, N - 1$ の、親からの辺の番号
6. 頂点 $0, 1, \dots, N - 1$ の、根からの深さ

4〜6 行目では、値のない頂点に `-1` を出力する。訪れた頂点がなければ、2・3 行目は空行とする。

$K = 0$ のとき、入力の 2 行目は空行である。

## 考え方

`dfs` の結果のフィールドを、そのまま出力する。時間は $O(N + M + K)$ 。

隣の頂点をまとめてスタックに積む実装では、訪問順がこの定義と変わる（サンプル `triangle`・`swapped_triangle`）。

## 実装例

### Rust

[`examples/dfs_order.rs`](../../examples/dfs_order.rs)

```rust
use competition::Graph;
use std::fmt::Write;

fn line(output: &mut String, values: impl IntoIterator<Item = impl std::fmt::Display>) {
    for (i, value) in values.into_iter().enumerate() {
        if i > 0 {
            output.push(' ');
        }
        write!(output, "{value}").unwrap();
    }
    output.push('\n');
}

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let directed = tokens.next().unwrap() == 1;
    let k = tokens.next().unwrap();
    let roots: Vec<_> = tokens.by_ref().take(k).collect();
    let edges = (0..m).map(|_| (tokens.next().unwrap(), tokens.next().unwrap()));
    let g = if directed {
        Graph::directed(n, edges)
    } else {
        Graph::undirected(n, edges)
    };
    let tree = g.dfs(roots);
    let mut output = format!("{}\n", tree.preorder.len());
    line(&mut output, tree.preorder);
    line(&mut output, tree.postorder);
    for values in [tree.parent, tree.parent_edge, tree.depth] {
        line(
            &mut output,
            values.into_iter().map(|v| v.map_or(-1, |v| v as i64)),
        );
    }
    output
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&input));
}
```

### Nim

[`nim/examples/dfs_order.nim`](../../nim/examples/dfs_order.nim)

```nim
import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, m, directed, k) = (sc.nextInt, sc.nextInt, sc.nextInt == 1, sc.nextInt)
  let roots = sc.ints(k)
  let edges = (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt))
  let g = if directed: Graph.directed(n, edges) else: Graph.undirected(n, edges)
  let tree = g.dfs(roots)
  echo tree.preorder.len
  for order in [tree.preorder, tree.postorder]: echo order.join(" ")
  for values in [tree.parent, tree.parentEdge, tree.depth]:
    echo values.iter.map(v => v.orMinusOne).collect.join(" ")

solve(initScanner(stdin.readAll))
```

## サンプル

### `binary_tree`

完全二分木の行きがけ・帰りがけ。

入力

[`tests/problems/dfs_order/binary_tree.in`](../../tests/problems/dfs_order/binary_tree.in)

```text
7 6 0 1
0
0 1
0 2
1 3
1 4
2 5
2 6
```

出力

[`tests/problems/dfs_order/binary_tree.out`](../../tests/problems/dfs_order/binary_tree.out)

```text
7
0 1 3 4 2 5 6
3 4 1 5 6 2 0
-1 0 0 1 1 2 2
-1 0 1 2 3 4 5
0 1 1 2 2 2 2
```

### `directed_cross`

2 つ目の木から 1 つ目の木への交差辺を無視する。

入力

[`tests/problems/dfs_order/directed_cross.in`](../../tests/problems/dfs_order/directed_cross.in)

```text
3 2 1 2
0 2
0 1
2 1
```

出力

[`tests/problems/dfs_order/directed_cross.out`](../../tests/problems/dfs_order/directed_cross.out)

```text
3
0 1 2
1 0 2
-1 0 -1
-1 0 -1
0 1 0
```

### `directed_cycle`

有向閉路（後退辺を無視する）。

入力

[`tests/problems/dfs_order/directed_cycle.in`](../../tests/problems/dfs_order/directed_cycle.in)

```text
4 4 1 1
0
0 1
1 2
2 0
2 3
```

出力

[`tests/problems/dfs_order/directed_cycle.out`](../../tests/problems/dfs_order/directed_cycle.out)

```text
4
0 1 2 3
3 2 1 0
-1 0 1 2
-1 0 1 3
0 1 2 3
```

### `directed_partial`

根への入辺は逆にたどらず、未到達の頂点を順に含めない。

入力

[`tests/problems/dfs_order/directed_partial.in`](../../tests/problems/dfs_order/directed_partial.in)

```text
4 3 1 1
1
0 1
1 2
3 2
```

出力

[`tests/problems/dfs_order/directed_partial.out`](../../tests/problems/dfs_order/directed_partial.out)

```text
2
1 2
2 1
-1 -1 1 -1
-1 -1 1 -1
-1 0 1 -1
```

### `directed_roots`

有向・根の重複・訪問済みの根。

入力

[`tests/problems/dfs_order/directed_roots.in`](../../tests/problems/dfs_order/directed_roots.in)

```text
3 3 1 3
2 0 2
0 1
0 2
2 1
```

出力

[`tests/problems/dfs_order/directed_roots.out`](../../tests/problems/dfs_order/directed_roots.out)

```text
3
2 1 0
1 2 0
-1 2 -1
-1 2 -1
0 1 0
```

### `earlier_root_reaches`

後の根が前の木で訪問済み。

入力

[`tests/problems/dfs_order/earlier_root_reaches.in`](../../tests/problems/dfs_order/earlier_root_reaches.in)

```text
2 1 0 2
0 1
0 1
```

出力

[`tests/problems/dfs_order/earlier_root_reaches.out`](../../tests/problems/dfs_order/earlier_root_reaches.out)

```text
2
0 1
1 0
-1 0
-1 0
0 1
```

### `forest_loops`

森・自己ループ・並行辺。

入力

[`tests/problems/dfs_order/forest_loops.in`](../../tests/problems/dfs_order/forest_loops.in)

```text
5 5 0 2
3 0
0 1
1 1
1 2
3 4
4 3
```

出力

[`tests/problems/dfs_order/forest_loops.out`](../../tests/problems/dfs_order/forest_loops.out)

```text
5
3 4 0 1 2
4 3 2 1 0
-1 0 1 -1 3
-1 0 2 -1 3
0 1 2 0 1
```

### `isolated_roots`

辺がなくても根の順を保ち、重複した根は飛ばす。

入力

[`tests/problems/dfs_order/isolated_roots.in`](../../tests/problems/dfs_order/isolated_roots.in)

```text
4 0 0 4
3 1 3 2
```

出力

[`tests/problems/dfs_order/isolated_roots.out`](../../tests/problems/dfs_order/isolated_roots.out)

```text
3
3 1 2
3 1 2
-1 -1 -1 -1
-1 -1 -1 -1
-1 0 0 0
```

### `loop_parallel`

自己ループの後に有向の並行辺があり、最初の辺の添字は 1。

入力

[`tests/problems/dfs_order/loop_parallel.in`](../../tests/problems/dfs_order/loop_parallel.in)

```text
3 4 1 1
0
0 0
0 2
0 2
2 2
```

出力

[`tests/problems/dfs_order/loop_parallel.out`](../../tests/problems/dfs_order/loop_parallel.out)

```text
2
0 2
2 0
-1 -1 0
-1 -1 1
0 -1 1
```

### `no_roots`

根なし。

入力

[`tests/problems/dfs_order/no_roots.in`](../../tests/problems/dfs_order/no_roots.in)

```text
3 1 0 0

0 1
```

出力

[`tests/problems/dfs_order/no_roots.out`](../../tests/problems/dfs_order/no_roots.out)

```text
0


-1 -1 -1
-1 -1 -1
-1 -1 -1
```

### `parallel_undirected`

無向の並行辺で `parent_edge` が小さい添字。

入力

[`tests/problems/dfs_order/parallel_undirected.in`](../../tests/problems/dfs_order/parallel_undirected.in)

```text
2 2 0 1
0
1 0
0 1
```

出力

[`tests/problems/dfs_order/parallel_undirected.out`](../../tests/problems/dfs_order/parallel_undirected.out)

```text
2
0 1
1 0
-1 0
-1 0
0 1
```

### `root_not_zero`

根が 0 でなく、辺が逆順。

入力

[`tests/problems/dfs_order/root_not_zero.in`](../../tests/problems/dfs_order/root_not_zero.in)

```text
4 3 0 1
2
2 3
1 2
0 1
```

出力

[`tests/problems/dfs_order/root_not_zero.out`](../../tests/problems/dfs_order/root_not_zero.out)

```text
4
2 3 1 0
3 0 1 2
1 2 -1 2
2 1 -1 0
2 1 0 1
```

### `single`

頂点 1 個。

入力

[`tests/problems/dfs_order/single.in`](../../tests/problems/dfs_order/single.in)

```text
1 0 0 1
0
```

出力

[`tests/problems/dfs_order/single.out`](../../tests/problems/dfs_order/single.out)

```text
1
0
0
-1
-1
0
```

### `swapped_triangle`

0 の隣接順が頂点番号と逆。2 から 1 に進む。

入力

[`tests/problems/dfs_order/swapped_triangle.in`](../../tests/problems/dfs_order/swapped_triangle.in)

```text
3 3 0 1
0
0 2
0 1
1 2
```

出力

[`tests/problems/dfs_order/swapped_triangle.out`](../../tests/problems/dfs_order/swapped_triangle.out)

```text
3
0 2 1
1 2 0
-1 2 0
-1 2 0
0 2 1
```

### `triangle`

隣接頂点をまとめて積む実装と順が違う例。

入力

[`tests/problems/dfs_order/triangle.in`](../../tests/problems/dfs_order/triangle.in)

```text
3 3 0 1
0
0 1
0 2
1 2
```

出力

[`tests/problems/dfs_order/triangle.out`](../../tests/problems/dfs_order/triangle.out)

```text
3
0 1 2
2 1 0
-1 0 1
-1 0 2
0 1 2
```
