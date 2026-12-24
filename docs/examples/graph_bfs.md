# 隣接リストで BFS を手書きする

自作の例題（問題 ID `graph_bfs`）

使うモジュール: [グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点 $M$ 辺の無向グラフがある。頂点には $1$ から $N$ の番号が付いている。頂点 $1$ から各頂点への、辺の本数の最小値を求めよ。

### 入力

```text
N M
u_1 v_1
…
u_M v_M
```

### 出力

頂点 $1, 2, \dots, N$ の順に、答えを 1 行ずつ出力する。到達できない頂点では `-1` を出力する。

### 制約

- $1 \le N \le 2 \times 10^5$
- $0 \le M \le 2 \times 10^5$
- $1 \le u_i, v_i \le N$
- 自己ループと並行辺を含むことがある。

## 考え方

`Graph` の `neighbors` だけを使い、キューによる BFS を自分で書く例である。頂点番号は読むときに 1 を引いて 0 始まりに直す。時間は $O(N + M)$ 。

距離だけが必要なら、[`bfs`](../modules/bfs/README.md) で `g.bfs([0]).dist` と書ける（[単一始点の距離](bfs_distance.md)）。途中の処理を変えたいときに、この形を使う。

## 実装例

### Rust

[`examples/graph_bfs.rs`](../../examples/graph_bfs.rs)

```rust
use competition::Graph;
use std::collections::VecDeque;

/// n (>= 1)、m、1 始まりの無向辺 m 本を読み、頂点 1 からの距離を返す。
/// 到達できない頂点の距離は -1 とする。
fn solve(input: &str) -> Vec<i64> {
    let mut tokens = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let edges = (0..m).map(|_| (tokens.next().unwrap() - 1, tokens.next().unwrap() - 1));
    let graph = Graph::undirected(n, edges);

    let mut dist = vec![-1; n];
    dist[0] = 0;
    let mut queue = VecDeque::from([0]);
    while let Some(u) = queue.pop_front() {
        for v in graph.neighbors(u) {
            if dist[v] == -1 {
                dist[v] = dist[u] + 1;
                queue.push_back(v);
            }
        }
    }
    dist
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    for d in solve(&input) {
        println!("{d}");
    }
}

#[test]
fn distances_include_source_and_unreachable_vertices() {
    assert_eq!(solve("1 0"), [0]);
    assert_eq!(
        solve("6 5\n2 1\n2 3\n2 3\n3 3\n6 3\n"),
        [0, 1, 2, -1, -1, 3]
    );
}

#[test]
fn finds_the_shorter_of_two_paths() {
    assert_eq!(solve("5 5\n1 2\n1 3\n3 4\n4 5\n2 5\n"), [0, 1, 1, 2, 2]);
}
```

### Nim

[`nim/examples/graph_bfs.nim`](../../nim/examples/graph_bfs.nim)

```nim
import competition
import std/deques

proc solve(sc: Scanner) =
  let (n, m) = (sc.nextInt, sc.nextInt)
  let g = Graph.undirected(n, (0 ..< m).iter.map(_ => (sc.nextInt1, sc.nextInt1)))
  var dist = newSeq[int](n)
  for d in dist.mitems: d = -1
  dist[0] = 0
  var queue = [0].toDeque
  while queue.len > 0:
    let u = queue.popFirst
    for v in g.neighbors(u):
      if dist[v] == -1:
        dist[v] = dist[u] + 1
        queue.addLast v
  for d in dist: stdout.writeLine d

solve(initScanner(stdin.readAll))
```

## サンプル

### `single`

頂点 1 個、辺なし。

入力

[`tests/problems/graph_bfs/single.in`](../../tests/problems/graph_bfs/single.in)

```text
1 0
```

出力

[`tests/problems/graph_bfs/single.out`](../../tests/problems/graph_bfs/single.out)

```text
0
```

### `two_paths`

長さの違う 2 本の経路。

入力

[`tests/problems/graph_bfs/two_paths.in`](../../tests/problems/graph_bfs/two_paths.in)

```text
5 5
1 2
1 3
3 4
4 5
2 5
```

出力

[`tests/problems/graph_bfs/two_paths.out`](../../tests/problems/graph_bfs/two_paths.out)

```text
0
1
1
2
2
```

### `unreachable`

並行辺・自己ループと、到達できない頂点。

入力

[`tests/problems/graph_bfs/unreachable.in`](../../tests/problems/graph_bfs/unreachable.in)

```text
6 5
2 1
2 3
2 3
3 3
6 3
```

出力

[`tests/problems/graph_bfs/unreachable.out`](../../tests/problems/graph_bfs/unreachable.out)

```text
0
1
2
-1
-1
3
```
