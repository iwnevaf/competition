# 最短路の復元（重み付き）

[Library Checker: Shortest Path](https://judge.yosupo.jp/problem/shortest_path)（問題 ID `shortest_path`）

使うモジュール: [Dijkstra 法](../modules/dijkstra/README.md)、[グラフ](../modules/graph/README.md)

## 問題の要約

$N$ 頂点 $M$ 辺の、重みが非負の有向グラフが与えられる。頂点 $s$ から $t$ への最短距離と、最短路を 1 つ求める。到達できなければ `-1` を出力する。

- $2 \le N \le 5 \cdot 10^5$
- $1 \le M \le 5 \cdot 10^5$
- 重みは $0$ 以上 $10^9$ 以下。

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

`dijkstra_to` の結果から、距離 `dist` と経路 `path` を取り出す。経路の辺は、`path` の隣り合う 2 頂点の組になる。時間は $O((N + M) \log (N + M))$ 。

## 実装例

### Rust

[`examples/library_checker_shortest_path.rs`](../../examples/library_checker_shortest_path.rs)

```rust
use competition::Graph;

fn solve(input: &str) -> String {
    let mut tokens = input.split_whitespace();
    let mut read = || tokens.next().unwrap().parse::<usize>().unwrap();
    let (n, m) = (read(), read());
    let (s, t) = (read(), read());
    let g = Graph::directed(n, (0..m).map(|_| (read(), read(), read() as u64)));
    use std::fmt::Write;
    let Some(r) = g.dijkstra_to([s], t) else {
        return "-1".to_string();
    };
    let path = r.path();
    let mut out = format!("{} {}", r.dist, path.len() - 1);
    for e in path.windows(2) {
        write!(out, "\n{} {}", e[0], e[1]).unwrap();
    }
    out
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
```

### Nim

[`nim/examples/library_checker_shortest_path.nim`](../../nim/examples/library_checker_shortest_path.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, m, s, t) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
  let g = Graph.directed(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)))
  let goal = g.dijkstraTo([s], t)
  if goal.isNone: echo -1
  else:
    let path = goal.get.path
    stdout.writeLine goal.get.dist, " ", path.len - 1
    for e in path.windows(2): stdout.writeLine e[0], " ", e[1]

solve(initScanner(stdin.readAll))
```
