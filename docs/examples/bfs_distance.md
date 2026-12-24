# 単一始点の距離

自作の例題（問題 ID `bfs_distance`）

使うモジュール: [BFS](../modules/bfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点 $M$ 辺のグラフがある。頂点には $0$ から $N - 1$ の番号が付いている。頂点 $s$ から各頂点への、辺の本数の最小値を求めよ。

グラフの種類は $D$ で表す。 $D = 0$ なら無向、 $D = 1$ なら $u_i$ から $v_i$ への有向とする。

### 制約

- $1 \le N \le 5 \cdot 10^5$
- $0 \le M \le 5 \cdot 10^5$
- $D \in \{0, 1\}$
- $0 \le s, u_i, v_i < N$
- 自己ループと並行辺を含むことがある。

### 入力

```text
N M D s
u_0 v_0
…
u_{M-1} v_{M-1}
```

### 出力

頂点 $0, 1, \dots, N - 1$ への答えを、空白区切りで 1 行に出力する。到達できない頂点では `-1` を出力する。

## 考え方

`bfs` の結果の `dist` が答えになる。到達しない頂点は `None`・`none` なので、出力のときに `-1` へ変換する。時間は $O(N + M)$ 。

経路は使わないので、`g.bfs([s]).dist` の代わりに `g.bfs_distances([s])` とも書ける。

## 実装例

### Rust

[`examples/bfs_distance.rs`](../../examples/bfs_distance.rs)

```rust
use competition::{Graph, bfs};

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let directed = tokens.next().unwrap() == 1;
    let s = tokens.next().unwrap();
    let edges = (0..m).map(|_| (tokens.next().unwrap(), tokens.next().unwrap()));
    let g = if directed {
        Graph::directed(n, edges)
    } else {
        Graph::undirected(n, edges)
    };
    bfs(&g, [s])
        .dist
        .into_iter()
        .map(|d| d.map_or(-1, |x| x as i64).to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
```

### Nim

[`nim/examples/bfs_distance.nim`](../../nim/examples/bfs_distance.nim)

```nim
import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, m, directed, s) = (sc.nextInt, sc.nextInt, sc.nextInt == 1, sc.nextInt)
  let edges = (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt))
  let g = if directed: Graph.directed(n, edges) else: Graph.undirected(n, edges)
  echo g.bfs([s]).dist.iter.map(d => d.orMinusOne).collect.join(" ")

solve(initScanner(stdin.readAll))
```

## サンプル

### `directed_cycle`

有向閉路。

入力

[`tests/problems/bfs_distance/directed_cycle.in`](../../tests/problems/bfs_distance/directed_cycle.in)

```text
4 4 1 0
0 1
1 2
2 0
2 3
```

出力

[`tests/problems/bfs_distance/directed_cycle.out`](../../tests/problems/bfs_distance/directed_cycle.out)

```text
0 1 2 3
```

### `directed_in`

有向で入る辺だけの始点。

入力

[`tests/problems/bfs_distance/directed_in.in`](../../tests/problems/bfs_distance/directed_in.in)

```text
3 2 1 1
0 1
2 1
```

出力

[`tests/problems/bfs_distance/directed_in.out`](../../tests/problems/bfs_distance/directed_in.out)

```text
-1 0 -1
```

### `directed_lifo_trap`

有向でも 2 経由より 1 経由の方が短い。

入力

[`tests/problems/bfs_distance/directed_lifo_trap.in`](../../tests/problems/bfs_distance/directed_lifo_trap.in)

```text
5 5 1 0
0 1
0 2
2 3
3 4
1 4
```

出力

[`tests/problems/bfs_distance/directed_lifo_trap.out`](../../tests/problems/bfs_distance/directed_lifo_trap.out)

```text
0 1 1 2 2
```

### `directed_parallel`

有向の並行辺と逆向きの辺。

入力

[`tests/problems/bfs_distance/directed_parallel.in`](../../tests/problems/bfs_distance/directed_parallel.in)

```text
3 4 1 0
0 1
0 1
1 0
2 1
```

出力

[`tests/problems/bfs_distance/directed_parallel.out`](../../tests/problems/bfs_distance/directed_parallel.out)

```text
0 1 -1
```

### `isolated_source`

辺がなく、始点が 0 以外。

入力

[`tests/problems/bfs_distance/isolated_source.in`](../../tests/problems/bfs_distance/isolated_source.in)

```text
2 0 0 1
```

出力

[`tests/problems/bfs_distance/isolated_source.out`](../../tests/problems/bfs_distance/isolated_source.out)

```text
-1 0
```

### `lifo_trap`

スタックで 2 から先に進むと、4 への距離を 3 で確定してしまう。

入力

[`tests/problems/bfs_distance/lifo_trap.in`](../../tests/problems/bfs_distance/lifo_trap.in)

```text
5 5 0 0
0 1
0 2
2 3
3 4
1 4
```

出力

[`tests/problems/bfs_distance/lifo_trap.out`](../../tests/problems/bfs_distance/lifo_trap.out)

```text
0 1 1 2 2
```

### `reverse_path`

辺が逆順のパス、始点が端。

入力

[`tests/problems/bfs_distance/reverse_path.in`](../../tests/problems/bfs_distance/reverse_path.in)

```text
4 3 0 3
2 3
1 2
0 1
```

出力

[`tests/problems/bfs_distance/reverse_path.out`](../../tests/problems/bfs_distance/reverse_path.out)

```text
3 2 1 0
```

### `self_loop_only`

始点に自己ループだけ。

入力

[`tests/problems/bfs_distance/self_loop_only.in`](../../tests/problems/bfs_distance/self_loop_only.in)

```text
1 1 0 0
0 0
```

出力

[`tests/problems/bfs_distance/self_loop_only.out`](../../tests/problems/bfs_distance/self_loop_only.out)

```text
0
```

### `single`

頂点 1 個・辺なし。

入力

[`tests/problems/bfs_distance/single.in`](../../tests/problems/bfs_distance/single.in)

```text
1 0 0 0
```

出力

[`tests/problems/bfs_distance/single.out`](../../tests/problems/bfs_distance/single.out)

```text
0
```

### `tie`

同じ距離の経路が複数。

入力

[`tests/problems/bfs_distance/tie.in`](../../tests/problems/bfs_distance/tie.in)

```text
5 5 0 0
0 1
0 2
1 3
2 3
3 4
```

出力

[`tests/problems/bfs_distance/tie.out`](../../tests/problems/bfs_distance/tie.out)

```text
0 1 1 2 3
```

### `undirected_back`

無向辺を入力と逆向きに 2 本たどる。

入力

[`tests/problems/bfs_distance/undirected_back.in`](../../tests/problems/bfs_distance/undirected_back.in)

```text
3 2 0 2
0 1
1 2
```

出力

[`tests/problems/bfs_distance/undirected_back.out`](../../tests/problems/bfs_distance/undirected_back.out)

```text
2 1 0
```

### `unreachable`

到達不能・自己ループ・並行辺。

入力

[`tests/problems/bfs_distance/unreachable.in`](../../tests/problems/bfs_distance/unreachable.in)

```text
6 5 0 1
1 1
1 2
2 1
2 3
4 5
```

出力

[`tests/problems/bfs_distance/unreachable.out`](../../tests/problems/bfs_distance/unreachable.out)

```text
-1 0 1 2 -1 -1
```
