# 重みが 0 か 1 の 1 点への距離

自作の例題（問題 ID `zero_one_bfs_target`）

使うモジュール: [BFS・0-1 BFS](../modules/bfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点 $M$ 辺の有向グラフがある。頂点には $0$ から $N - 1$ の番号が付いている。 $i$ 番目の辺は、頂点 $u_i$ から $v_i$ へ向かい、重み $w_i$ を持つ。

頂点 $s$ から頂点 $t$ への経路の、**重みの和**の最小値を求めよ。

### 制約

- $1 \le N \le 5 \cdot 10^5$
- $0 \le M \le 5 \cdot 10^5$
- $0 \le s, t, u_i, v_i < N$
- $w_i \in \{0, 1\}$
- 自己ループと並行辺を含むことがある。

### 入力

```text
N M s t
u_0 v_0 w_0
…
u_{M-1} v_{M-1} w_{M-1}
```

### 出力

答えを出力する。到達できなければ `-1` を出力する。

## 考え方

重みが 0 か 1 だけなので、優先度付きキューを使わない 0-1 BFS で、 $O(N + M)$ で求まる。1 点への距離だけが必要なので `zero_one_bfs_distance` を使う。

## 実装例

### Rust

[`examples/zero_one_bfs_target.rs`](../../examples/zero_one_bfs_target.rs)

```rust
use competition::Graph;

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());
    let mut read = || tokens.next().unwrap();
    let (n, m, s, t) = (read(), read(), read(), read());
    let edges = (0..m).map(|_| (read(), read(), u8::try_from(read()).unwrap()));
    let g = Graph::directed(n, edges);
    g.zero_one_bfs_distance([s], t)
        .map_or(-1, |d| d as i64)
        .to_string()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
```

### Nim

[`nim/examples/zero_one_bfs_target.nim`](../../nim/examples/zero_one_bfs_target.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, m, s, t) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
  let g = Graph.directed(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)))
  echo g.zeroOneBfsDistance([s], t).orMinusOne

solve(initScanner(stdin.readAll))
```

## サンプル

### `improvement`

`3 3 0 2 / 0 2 1 / 0 1 0 / 1 2 0`。

入力

[`tests/problems/zero_one_bfs_target/improvement.in`](../../tests/problems/zero_one_bfs_target/improvement.in)

```text
3 3 0 2
0 2 1
0 1 0
1 2 0
```

出力

[`tests/problems/zero_one_bfs_target/improvement.out`](../../tests/problems/zero_one_bfs_target/improvement.out)

```text
0
```

### `lifo_trap`

`5 5 0 4 / 0 1 1 / 0 2 1 / 2 3 1 / 3 4 1 / 1 4 1`。

入力

[`tests/problems/zero_one_bfs_target/lifo_trap.in`](../../tests/problems/zero_one_bfs_target/lifo_trap.in)

```text
5 5 0 4
0 1 1
0 2 1
2 3 1
3 4 1
1 4 1
```

出力

[`tests/problems/zero_one_bfs_target/lifo_trap.out`](../../tests/problems/zero_one_bfs_target/lifo_trap.out)

```text
2
```

### `long_zero_chain`

`5 5 0 4 / 0 4 1 / 0 1 0 / 1 2 0 / 2 3 0 / 3 4 0`。

入力

[`tests/problems/zero_one_bfs_target/long_zero_chain.in`](../../tests/problems/zero_one_bfs_target/long_zero_chain.in)

```text
5 5 0 4
0 4 1
0 1 0
1 2 0
2 3 0
3 4 0
```

出力

[`tests/problems/zero_one_bfs_target/long_zero_chain.out`](../../tests/problems/zero_one_bfs_target/long_zero_chain.out)

```text
0
```

### `parallel_self_loop`

`2 3 0 1 / 0 0 0 / 0 1 1 / 0 1 0`。

入力

[`tests/problems/zero_one_bfs_target/parallel_self_loop.in`](../../tests/problems/zero_one_bfs_target/parallel_self_loop.in)

```text
2 3 0 1
0 0 0
0 1 1
0 1 0
```

出力

[`tests/problems/zero_one_bfs_target/parallel_self_loop.out`](../../tests/problems/zero_one_bfs_target/parallel_self_loop.out)

```text
0
```

### `same`

`1 0 0 0`。

入力

[`tests/problems/zero_one_bfs_target/same.in`](../../tests/problems/zero_one_bfs_target/same.in)

```text
1 0 0 0
```

出力

[`tests/problems/zero_one_bfs_target/same.out`](../../tests/problems/zero_one_bfs_target/same.out)

```text
0
```

### `target_out_only`

`3 2 0 2 / 0 1 1 / 2 0 0`。

入力

[`tests/problems/zero_one_bfs_target/target_out_only.in`](../../tests/problems/zero_one_bfs_target/target_out_only.in)

```text
3 2 0 2
0 1 1
2 0 0
```

出力

[`tests/problems/zero_one_bfs_target/target_out_only.out`](../../tests/problems/zero_one_bfs_target/target_out_only.out)

```text
-1
```

### `target_zero`

`3 2 2 0 / 2 1 1 / 1 0 0`。

入力

[`tests/problems/zero_one_bfs_target/target_zero.in`](../../tests/problems/zero_one_bfs_target/target_zero.in)

```text
3 2 2 0
2 1 1
1 0 0
```

出力

[`tests/problems/zero_one_bfs_target/target_zero.out`](../../tests/problems/zero_one_bfs_target/target_zero.out)

```text
1
```

### `unreachable`

`2 1 1 0 / 0 1 0`。

入力

[`tests/problems/zero_one_bfs_target/unreachable.in`](../../tests/problems/zero_one_bfs_target/unreachable.in)

```text
2 1 1 0
0 1 0
```

出力

[`tests/problems/zero_one_bfs_target/unreachable.out`](../../tests/problems/zero_one_bfs_target/unreachable.out)

```text
-1
```

### `zero_cycle`

`4 4 0 3 / 0 1 0 / 1 2 0 / 2 0 0 / 2 3 1`。

入力

[`tests/problems/zero_one_bfs_target/zero_cycle.in`](../../tests/problems/zero_one_bfs_target/zero_cycle.in)

```text
4 4 0 3
0 1 0
1 2 0
2 0 0
2 3 1
```

出力

[`tests/problems/zero_one_bfs_target/zero_cycle.out`](../../tests/problems/zero_one_bfs_target/zero_cycle.out)

```text
1
```

### `zero_edge`

`2 1 0 1 / 0 1 0`。

入力

[`tests/problems/zero_one_bfs_target/zero_edge.in`](../../tests/problems/zero_one_bfs_target/zero_edge.in)

```text
2 1 0 1
0 1 0
```

出力

[`tests/problems/zero_one_bfs_target/zero_edge.out`](../../tests/problems/zero_one_bfs_target/zero_edge.out)

```text
0
```
