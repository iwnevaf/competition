# 二部グラフの判定

自作の例題（問題 ID `dfs_bipartite`）

使うモジュール: [DFS](../modules/dfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点 $M$ 辺の無向グラフがある。頂点には $0$ から $N - 1$ の番号が付いている。頂点を 2 色で塗り、どの辺の両端も異なる色にできるか判定せよ。

### 入力

```text
N M
u_0 v_0
…
u_{M-1} v_{M-1}
```

### 出力

できるなら `Yes`、できないなら `No` を出力する。

### 制約

- $1 \le N \le 5 \cdot 10^5$
- $0 \le M \le 5 \cdot 10^5$
- $0 \le u_i, v_i < N$
- 自己ループと並行辺を含むことがある。

## 考え方

連結成分ごとに根の色を決めると、DFS 木の辺をたどって残りの色が決まる。頂点の色は深さの偶奇になるので、すべての辺について、両端の `depth` の偶奇が異なるかを調べればよい。自己ループは両端が同じ頂点なので、必ず `No` になる。時間は $O(N + M)$ 。

## 実装例

### Rust

[`examples/dfs_bipartite.rs`](../../examples/dfs_bipartite.rs)

```rust
use competition::Graph;

fn solve(input: &str) -> bool {
    let mut tokens = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let g = Graph::undirected(
        n,
        (0..m).map(|_| (tokens.next().unwrap(), tokens.next().unwrap())),
    );
    let tree = g.dfs(0..n);
    let color: Vec<_> = tree.depth.into_iter().map(|d| d.unwrap() % 2).collect();
    (0..n).all(|u| g.neighbors(u).all(|v| color[u] != color[v]))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", if solve(&input) { "Yes" } else { "No" });
}
```

### Nim

[`nim/examples/dfs_bipartite.nim`](../../nim/examples/dfs_bipartite.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, m) = (sc.nextInt, sc.nextInt)
  let g = Graph.undirected(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt)))
  let color = g.dfs(0 ..< n).depth.iter.map(d => d.get mod 2).collect
  echo yesNo((0 ..< n).iter.all(u => g.neighbors(u).all(v => color[u] != color[v])))

solve(initScanner(stdin.readAll))
```

## サンプル

### `complete_bipartite`

複数の偶閉路を共有する完全二部グラフ。

入力

[`tests/problems/dfs_bipartite/complete_bipartite.in`](../../tests/problems/dfs_bipartite/complete_bipartite.in)

```text
5 6
0 1
0 3
0 4
2 1
2 3
2 4
```

出力

[`tests/problems/dfs_bipartite/complete_bipartite.out`](../../tests/problems/dfs_bipartite/complete_bipartite.out)

```text
Yes
```

### `late_self_loop`

先頭の成分は二部グラフで、別の成分に自己ループがある。

入力

[`tests/problems/dfs_bipartite/late_self_loop.in`](../../tests/problems/dfs_bipartite/late_self_loop.in)

```text
4 3
0 1
1 2
3 3
```

出力

[`tests/problems/dfs_bipartite/late_self_loop.out`](../../tests/problems/dfs_bipartite/late_self_loop.out)

```text
No
```

### `mixed_components`

偶閉路・辺 1 本・孤立点の組み合わせ。

入力

[`tests/problems/dfs_bipartite/mixed_components.in`](../../tests/problems/dfs_bipartite/mixed_components.in)

```text
7 5
0 1
1 2
2 3
3 0
4 5
```

出力

[`tests/problems/dfs_bipartite/mixed_components.out`](../../tests/problems/dfs_bipartite/mixed_components.out)

```text
Yes
```

### `no_edges`

辺なし。

入力

[`tests/problems/dfs_bipartite/no_edges.in`](../../tests/problems/dfs_bipartite/no_edges.in)

```text
3 0
```

出力

[`tests/problems/dfs_bipartite/no_edges.out`](../../tests/problems/dfs_bipartite/no_edges.out)

```text
Yes
```

### `odd_cycle5`

長さ 5 の奇閉路。

入力

[`tests/problems/dfs_bipartite/odd_cycle5.in`](../../tests/problems/dfs_bipartite/odd_cycle5.in)

```text
5 5
0 1
1 2
2 3
3 4
4 0
```

出力

[`tests/problems/dfs_bipartite/odd_cycle5.out`](../../tests/problems/dfs_bipartite/odd_cycle5.out)

```text
No
```

### `parallel`

並行辺。

入力

[`tests/problems/dfs_bipartite/parallel.in`](../../tests/problems/dfs_bipartite/parallel.in)

```text
2 2
0 1
0 1
```

出力

[`tests/problems/dfs_bipartite/parallel.out`](../../tests/problems/dfs_bipartite/parallel.out)

```text
Yes
```

### `second_component`

2 つ目の成分にだけ奇閉路。

入力

[`tests/problems/dfs_bipartite/second_component.in`](../../tests/problems/dfs_bipartite/second_component.in)

```text
5 4
0 1
2 3
3 4
4 2
```

出力

[`tests/problems/dfs_bipartite/second_component.out`](../../tests/problems/dfs_bipartite/second_component.out)

```text
No
```

### `self_loop`

自己ループ。

入力

[`tests/problems/dfs_bipartite/self_loop.in`](../../tests/problems/dfs_bipartite/self_loop.in)

```text
1 1
0 0
```

出力

[`tests/problems/dfs_bipartite/self_loop.out`](../../tests/problems/dfs_bipartite/self_loop.out)

```text
No
```

### `square`

偶閉路。

入力

[`tests/problems/dfs_bipartite/square.in`](../../tests/problems/dfs_bipartite/square.in)

```text
4 4
0 1
1 2
2 3
3 0
```

出力

[`tests/problems/dfs_bipartite/square.out`](../../tests/problems/dfs_bipartite/square.out)

```text
Yes
```

### `star`

星形の葉は行きがけ順の番号の偶奇が異なっても、深さが同じなので同色になる。

入力

[`tests/problems/dfs_bipartite/star.in`](../../tests/problems/dfs_bipartite/star.in)

```text
4 3
0 1
0 2
0 3
```

出力

[`tests/problems/dfs_bipartite/star.out`](../../tests/problems/dfs_bipartite/star.out)

```text
Yes
```

### `triangle`

奇閉路。

入力

[`tests/problems/dfs_bipartite/triangle.in`](../../tests/problems/dfs_bipartite/triangle.in)

```text
3 3
0 1
1 2
2 0
```

出力

[`tests/problems/dfs_bipartite/triangle.out`](../../tests/problems/dfs_bipartite/triangle.out)

```text
No
```
