# 重みが 0 か 1 の距離

自作の例題（問題 ID `zero_one_bfs_distance`）

使うモジュール: [BFS・0-1 BFS](../modules/bfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点 $M$ 辺のグラフがある。頂点には $0$ から $N - 1$ の番号が付いている。 $i$ 番目の辺は頂点 $u_i$ と $v_i$ を結び、重み $c_i$ を持つ。頂点 $s$ から各頂点への経路の、重みの和の最小値を求めよ。

グラフの種類は $D$ で表す。 $D = 0$ なら無向、 $D = 1$ なら $u_i$ から $v_i$ への有向とする。

### 入力

```text
N M D s
u_0 v_0 c_0
…
u_{M-1} v_{M-1} c_{M-1}
```

### 出力

頂点 $0, 1, \dots, N - 1$ への答えを、空白区切りで 1 行に出力する。到達できない頂点では `-1` を出力する。

### 制約

- $1 \le N \le 5 \cdot 10^5$
- $0 \le M \le 5 \cdot 10^5$
- $D \in \{0, 1\}$
- $0 \le s, u_i, v_i < N$
- $c_i \in \{0, 1\}$
- 自己ループと並行辺を含むことがある。

## 考え方

`zero_one_bfs` の結果の `dist` が答えになる。重み 0 の辺の先を優先して調べることで、優先度付きキューを使わずに $O(N + M)$ で求まる。

## 実装例

### Rust

[`examples/zero_one_bfs_distance.rs`](../../examples/zero_one_bfs_distance.rs)

```rust
use competition::{Graph, zero_one_bfs};

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let directed = tokens.next().unwrap() == 1;
    let s = tokens.next().unwrap();
    let edges = (0..m).map(|_| {
        (
            tokens.next().unwrap(),
            tokens.next().unwrap(),
            u8::try_from(tokens.next().unwrap()).unwrap(),
        )
    });
    let g = if directed {
        Graph::directed(n, edges)
    } else {
        Graph::undirected(n, edges)
    };
    zero_one_bfs(&g, [s])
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

[`nim/examples/zero_one_bfs_distance.nim`](../../nim/examples/zero_one_bfs_distance.nim)

```nim
import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, m, directed, s) = (sc.nextInt, sc.nextInt, sc.nextInt == 1, sc.nextInt)
  let edges = (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt))
  let g = if directed: Graph.directed(n, edges) else: Graph.undirected(n, edges)
  echo g.zeroOneBfs([s]).dist.iter.map(d => d.orMinusOne).collect.join(" ")

solve(initScanner(stdin.readAll))
```

## サンプル

### `directed_one_back`

`undirected_back` と同じ辺を有向にすると、重み 1 の辺を逆向きにたどれない。

入力

[`tests/problems/zero_one_bfs_distance/directed_one_back.in`](../../tests/problems/zero_one_bfs_distance/directed_one_back.in)

```text
3 2 1 0
1 0 1
2 1 0
```

出力

[`tests/problems/zero_one_bfs_distance/directed_one_back.out`](../../tests/problems/zero_one_bfs_distance/directed_one_back.out)

```text
0 -1 -1
```

### `directed_zero_back`

重み 0 の逆向きの辺は使えない。

入力

[`tests/problems/zero_one_bfs_distance/directed_zero_back.in`](../../tests/problems/zero_one_bfs_distance/directed_zero_back.in)

```text
3 2 1 0
0 1 1
2 1 0
```

出力

[`tests/problems/zero_one_bfs_distance/directed_zero_back.out`](../../tests/problems/zero_one_bfs_distance/directed_zero_back.out)

```text
0 1 -1
```

### `isolated_source`

辺がなく、始点が 0 以外。

入力

[`tests/problems/zero_one_bfs_distance/isolated_source.in`](../../tests/problems/zero_one_bfs_distance/isolated_source.in)

```text
2 0 0 1
```

出力

[`tests/problems/zero_one_bfs_distance/isolated_source.out`](../../tests/problems/zero_one_bfs_distance/isolated_source.out)

```text
-1 0
```

### `long_zero_chain`

重み 0 の長い鎖が重み 1 の近道に勝つ。

入力

[`tests/problems/zero_one_bfs_distance/long_zero_chain.in`](../../tests/problems/zero_one_bfs_distance/long_zero_chain.in)

```text
5 5 1 0
0 1 0
1 2 0
2 3 0
3 4 0
0 4 1
```

出力

[`tests/problems/zero_one_bfs_distance/long_zero_chain.out`](../../tests/problems/zero_one_bfs_distance/long_zero_chain.out)

```text
0 0 0 0 0
```

### `mixed`

辺の本数が同じ 2 つの経路のうち、重みの和が小さい方を選ぶ。

入力

[`tests/problems/zero_one_bfs_distance/mixed.in`](../../tests/problems/zero_one_bfs_distance/mixed.in)

```text
6 6 1 0
0 1 1
1 2 1
2 3 1
0 4 0
4 5 1
5 3 0
```

出力

[`tests/problems/zero_one_bfs_distance/mixed.out`](../../tests/problems/zero_one_bfs_distance/mixed.out)

```text
0 1 2 1 0 1
```

### `parallel_zero_first`

並行辺のうち重み 0 の辺を先に入力する。

入力

[`tests/problems/zero_one_bfs_distance/parallel_zero_first.in`](../../tests/problems/zero_one_bfs_distance/parallel_zero_first.in)

```text
2 2 1 0
0 1 0
0 1 1
```

出力

[`tests/problems/zero_one_bfs_distance/parallel_zero_first.out`](../../tests/problems/zero_one_bfs_distance/parallel_zero_first.out)

```text
0 0
```

### `relax_later`

重み 1 で先に見つけた頂点が、後から重み 0 の経路で短くなる。

入力

[`tests/problems/zero_one_bfs_distance/relax_later.in`](../../tests/problems/zero_one_bfs_distance/relax_later.in)

```text
4 4 1 0
0 3 1
0 1 1
0 2 0
2 3 0
```

出力

[`tests/problems/zero_one_bfs_distance/relax_later.out`](../../tests/problems/zero_one_bfs_distance/relax_later.out)

```text
0 1 0 0
```

### `single`

頂点 1 個・辺なし。

入力

[`tests/problems/zero_one_bfs_distance/single.in`](../../tests/problems/zero_one_bfs_distance/single.in)

```text
1 0 1 0
```

出力

[`tests/problems/zero_one_bfs_distance/single.out`](../../tests/problems/zero_one_bfs_distance/single.out)

```text
0
```

### `undirected`

無向で両方向に使う。

入力

[`tests/problems/zero_one_bfs_distance/undirected.in`](../../tests/problems/zero_one_bfs_distance/undirected.in)

```text
3 2 0 2
0 1 1
1 2 0
```

出力

[`tests/problems/zero_one_bfs_distance/undirected.out`](../../tests/problems/zero_one_bfs_distance/undirected.out)

```text
1 0 0
```

### `undirected_back`

重み 1、0 の無向辺を入力と逆向きにたどる。

入力

[`tests/problems/zero_one_bfs_distance/undirected_back.in`](../../tests/problems/zero_one_bfs_distance/undirected_back.in)

```text
3 2 0 0
1 0 1
2 1 0
```

出力

[`tests/problems/zero_one_bfs_distance/undirected_back.out`](../../tests/problems/zero_one_bfs_distance/undirected_back.out)

```text
0 1 1
```

### `unreachable`

到達不能・自己ループ・同じ向きで重みの違う並行辺。

入力

[`tests/problems/zero_one_bfs_distance/unreachable.in`](../../tests/problems/zero_one_bfs_distance/unreachable.in)

```text
4 4 1 1
1 1 1
1 2 1
1 2 0
3 0 0
```

出力

[`tests/problems/zero_one_bfs_distance/unreachable.out`](../../tests/problems/zero_one_bfs_distance/unreachable.out)

```text
-1 0 0 -1
```

### `zero_cycle`

重み 0 の閉路。

入力

[`tests/problems/zero_one_bfs_distance/zero_cycle.in`](../../tests/problems/zero_one_bfs_distance/zero_cycle.in)

```text
4 4 1 0
0 1 0
1 2 0
2 0 0
2 3 1
```

出力

[`tests/problems/zero_one_bfs_distance/zero_cycle.out`](../../tests/problems/zero_one_bfs_distance/zero_cycle.out)

```text
0 0 0 1
```

### `zero_self_loop`

重み 0・1 の自己ループ。

入力

[`tests/problems/zero_one_bfs_distance/zero_self_loop.in`](../../tests/problems/zero_one_bfs_distance/zero_self_loop.in)

```text
2 3 1 0
0 0 0
0 0 1
0 1 1
```

出力

[`tests/problems/zero_one_bfs_distance/zero_self_loop.out`](../../tests/problems/zero_one_bfs_distance/zero_self_loop.out)

```text
0 1
```
