# 最も近い始点までの距離

自作の例題（問題 ID `bfs_multi_source`）

使うモジュール: [BFS](../modules/bfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点 $M$ 辺の無向グラフと、 $K$ 個の始点 $s_0, \dots, s_{K-1}$ がある。頂点には $0$ から $N - 1$ の番号が付いている。各頂点について、最も近い始点からの辺の本数を求めよ。

### 入力

```text
N M K
s_0 … s_{K-1}
u_0 v_0
…
u_{M-1} v_{M-1}
```

### 出力

頂点 $0, 1, \dots, N - 1$ の順に、答えを空白区切りで 1 行に出力する。どの始点からも到達できない頂点では `-1` を出力する。

$K = 0$ のとき、入力の 2 行目は空行である。

### 制約

- $1 \le N \le 5 \cdot 10^5$
- $0 \le M \le 5 \cdot 10^5$
- $0 \le K \le 5 \cdot 10^5$
- $0 \le s_i, u_i, v_i < N$
- 始点は重複することがある。
- 自己ループと並行辺を含むことがある。

## 考え方

始点ごとに BFS をすると $O(K(N + M))$ かかる。`bfs` に始点の列をまとめて渡すと、すべての始点を距離 $0$ として同時に始めるので、1 回の探索で、最も近い始点からの距離が求まる。時間は $O(N + M + K)$ 。

## 実装例

### Rust

[`examples/bfs_multi_source.rs`](../../examples/bfs_multi_source.rs)

```rust
use competition::Graph;

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let k = tokens.next().unwrap();
    let sources: Vec<_> = tokens.by_ref().take(k).collect();
    let edges = (0..m).map(|_| (tokens.next().unwrap(), tokens.next().unwrap()));
    let g = Graph::undirected(n, edges);
    g.bfs(sources)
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

[`nim/examples/bfs_multi_source.nim`](../../nim/examples/bfs_multi_source.nim)

```nim
import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, m, k) = (sc.nextInt, sc.nextInt, sc.nextInt)
  let sources = sc.ints(k)
  let g = Graph.undirected(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt)))
  echo g.bfs(sources).dist.iter.map(d => d.orMinusOne).collect.join(" ")

solve(initScanner(stdin.readAll))
```

## サンプル

### `adjacent_sources`

隣接する始点はどちらも探索前に距離 0 にする。

入力

[`tests/problems/bfs_multi_source/adjacent_sources.in`](../../tests/problems/bfs_multi_source/adjacent_sources.in)

```text
3 2 2
0 1
0 1
1 2
```

出力

[`tests/problems/bfs_multi_source/adjacent_sources.out`](../../tests/problems/bfs_multi_source/adjacent_sources.out)

```text
0 0 1
```

### `all`

全頂点が始点。

入力

[`tests/problems/bfs_multi_source/all.in`](../../tests/problems/bfs_multi_source/all.in)

```text
3 1 3
0 1 2
0 1
```

出力

[`tests/problems/bfs_multi_source/all.out`](../../tests/problems/bfs_multi_source/all.out)

```text
0 0 0
```

### `duplicate`

重複した始点。

入力

[`tests/problems/bfs_multi_source/duplicate.in`](../../tests/problems/bfs_multi_source/duplicate.in)

```text
3 1 3
2 2 0
0 1
```

出力

[`tests/problems/bfs_multi_source/duplicate.out`](../../tests/problems/bfs_multi_source/duplicate.out)

```text
0 1 0
```

### `empty`

始点なし。

入力

[`tests/problems/bfs_multi_source/empty.in`](../../tests/problems/bfs_multi_source/empty.in)

```text
2 1 0

0 1
```

出力

[`tests/problems/bfs_multi_source/empty.out`](../../tests/problems/bfs_multi_source/empty.out)

```text
-1 -1
```

### `interleaved`

始点が交互に並ぶパス。

入力

[`tests/problems/bfs_multi_source/interleaved.in`](../../tests/problems/bfs_multi_source/interleaved.in)

```text
5 4 2
1 3
0 1
1 2
2 3
3 4
```

出力

[`tests/problems/bfs_multi_source/interleaved.out`](../../tests/problems/bfs_multi_source/interleaved.out)

```text
1 0 1 0 1
```

### `isolated_source`

孤立した始点と、始点のない成分。

入力

[`tests/problems/bfs_multi_source/isolated_source.in`](../../tests/problems/bfs_multi_source/isolated_source.in)

```text
5 2 2
4 0
0 1
2 3
```

出力

[`tests/problems/bfs_multi_source/isolated_source.out`](../../tests/problems/bfs_multi_source/isolated_source.out)

```text
0 1 -1 -1 0
```

### `lifo_trap`

始点が 1 個でも、スタックで先に見つけた経路が最短とは限らない。

入力

[`tests/problems/bfs_multi_source/lifo_trap.in`](../../tests/problems/bfs_multi_source/lifo_trap.in)

```text
5 5 1
0
0 1
0 2
2 3
3 4
1 4
```

出力

[`tests/problems/bfs_multi_source/lifo_trap.out`](../../tests/problems/bfs_multi_source/lifo_trap.out)

```text
0 1 1 2 2
```

### `path_two_ends`

パスの両端が始点。中央で両方からの距離が等しくなる。

入力

[`tests/problems/bfs_multi_source/path_two_ends.in`](../../tests/problems/bfs_multi_source/path_two_ends.in)

```text
7 6 2
0 6
0 1
1 2
2 3
3 4
4 5
5 6
```

出力

[`tests/problems/bfs_multi_source/path_two_ends.out`](../../tests/problems/bfs_multi_source/path_two_ends.out)

```text
0 1 2 3 2 1 0
```

### `two_components`

始点ごとに別の成分。

入力

[`tests/problems/bfs_multi_source/two_components.in`](../../tests/problems/bfs_multi_source/two_components.in)

```text
6 4 2
0 5
0 1
1 2
2 3
4 5
```

出力

[`tests/problems/bfs_multi_source/two_components.out`](../../tests/problems/bfs_multi_source/two_components.out)

```text
0 1 2 3 1 0
```
