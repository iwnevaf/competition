# 重みが 0 か 1 の最短路

自作の例題（問題 ID `zero_one_bfs_shortest_path`）

使うモジュール: [BFS・0-1 BFS](../modules/bfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点 $M$ 辺の有向グラフがある。頂点には $0$ から $N - 1$ の番号が付いている。 $i$ 番目の辺は、頂点 $u_i$ から $v_i$ へ向かい、重み $w_i$ を持つ。

頂点 $s$ から頂点 $t$ への、重みの和が最小の経路を 1 つ求めよ。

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

1 行目に重みの和の最小値、2 行目に経路の頂点を $s$ から $t$ まで空白区切りで出力する。到達できなければ、`-1` だけを出力する。

経路は同じ頂点を 2 度通ってはならない。条件を満たす経路が複数あれば、どれを出力してもよい。

## 考え方

`zero_one_bfs_to` の結果から、距離 `dist` と経路 `path` を取り出す。重み 0 の辺があるので、経路の辺の本数は距離と一致するとは限らない。時間は $O(N + M)$ 。

## 実装例

### Rust

[`examples/zero_one_bfs_shortest_path.rs`](../../examples/zero_one_bfs_shortest_path.rs)

```rust
use competition::Graph;

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let s = tokens.next().unwrap();
    let t = tokens.next().unwrap();
    let edges = (0..m).map(|_| {
        (
            tokens.next().unwrap(),
            tokens.next().unwrap(),
            u8::try_from(tokens.next().unwrap()).unwrap(),
        )
    });
    let g = Graph::directed(n, edges);
    match g.zero_one_bfs_to([s], t) {
        Some(result) => {
            let path = result.path();
            let vertices = path
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            format!("{}\n{vertices}", result.dist)
        }
        None => "-1".to_owned(),
    }
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
```

### Nim

[`nim/examples/zero_one_bfs_shortest_path.nim`](../../nim/examples/zero_one_bfs_shortest_path.nim)

```nim
import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, m, s, t) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
  let g = Graph.directed(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)))
  let goal = g.zeroOneBfsTo([s], t)
  if goal.isNone: echo -1
  else:
    echo goal.get.dist
    echo goal.get.path.join(" ")

solve(initScanner(stdin.readAll))
```

## サンプル

どのサンプルも、条件を満たす経路は 1 つだけである。

### `improvement`

`3 3 0 2 / 0 2 1 / 0 1 0 / 1 2 0`。

入力

[`tests/problems/zero_one_bfs_shortest_path/improvement.in`](../../tests/problems/zero_one_bfs_shortest_path/improvement.in)

```text
3 3 0 2
0 2 1
0 1 0
1 2 0
```

出力

[`tests/problems/zero_one_bfs_shortest_path/improvement.out`](../../tests/problems/zero_one_bfs_shortest_path/improvement.out)

```text
0
0 1 2
```

### `parallel_self_loop`

`2 3 0 1 / 0 0 0 / 0 1 1 / 0 1 0`。

入力

[`tests/problems/zero_one_bfs_shortest_path/parallel_self_loop.in`](../../tests/problems/zero_one_bfs_shortest_path/parallel_self_loop.in)

```text
2 3 0 1
0 0 0
0 1 1
0 1 0
```

出力

[`tests/problems/zero_one_bfs_shortest_path/parallel_self_loop.out`](../../tests/problems/zero_one_bfs_shortest_path/parallel_self_loop.out)

```text
0
0 1
```

### `same`

`1 0 0 0`。

入力

[`tests/problems/zero_one_bfs_shortest_path/same.in`](../../tests/problems/zero_one_bfs_shortest_path/same.in)

```text
1 0 0 0
```

出力

[`tests/problems/zero_one_bfs_shortest_path/same.out`](../../tests/problems/zero_one_bfs_shortest_path/same.out)

```text
0
0
```

### `unreachable`

`2 1 1 0 / 0 1 0`。

入力

[`tests/problems/zero_one_bfs_shortest_path/unreachable.in`](../../tests/problems/zero_one_bfs_shortest_path/unreachable.in)

```text
2 1 1 0
0 1 0
```

出力

[`tests/problems/zero_one_bfs_shortest_path/unreachable.out`](../../tests/problems/zero_one_bfs_shortest_path/unreachable.out)

```text
-1
```

### `zero_cycle`

`4 4 0 3 / 0 1 0 / 1 2 0 / 2 0 0 / 2 3 1`。

入力

[`tests/problems/zero_one_bfs_shortest_path/zero_cycle.in`](../../tests/problems/zero_one_bfs_shortest_path/zero_cycle.in)

```text
4 4 0 3
0 1 0
1 2 0
2 0 0
2 3 1
```

出力

[`tests/problems/zero_one_bfs_shortest_path/zero_cycle.out`](../../tests/problems/zero_one_bfs_shortest_path/zero_cycle.out)

```text
1
0 1 2 3
```
