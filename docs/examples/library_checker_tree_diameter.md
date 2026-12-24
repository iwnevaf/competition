# 木の直径

[Library Checker: Tree Diameter](https://judge.yosupo.jp/problem/tree_diameter)（問題 ID `tree_diameter`）

使うモジュール: [DFS](../modules/dfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題の要約

$N$ 頂点の重み付きの木が与えられる。2 頂点間の距離（辺の重みの和）の最大値と、それを達成する経路の頂点の列を求める。経路が複数あれば、どれを出力してもよい。

- $1 \le N \le 5 \cdot 10^5$
- 重みは $1$ 以上 $10^9$ 以下。

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

ある頂点から最も遠い頂点 $x$ を求め、次に $x$ から最も遠い頂点 $y$ を求めると、重みが非負なので、 $x$ と $y$ の間の経路が直径になる。

根からの距離は、`preorder` の順に、親の距離に辺の重みを足して求める。辺の重みは `parent_edge` の添字で辺の列から引く。経路は、2 回目の探索の `path_to(y)` で得られる。時間は $O(N)$ 。

## 実装例

### Rust

[`examples/library_checker_tree_diameter.rs`](../../examples/library_checker_tree_diameter.rs)

```rust
use competition::Graph;

fn solve(input: &str) -> (u64, Vec<usize>) {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let edges: Vec<(usize, usize, u64)> = (1..n)
        .map(|_| {
            (
                tokens.next().unwrap().parse().unwrap(),
                tokens.next().unwrap().parse().unwrap(),
                tokens.next().unwrap().parse().unwrap(),
            )
        })
        .collect();
    let g = Graph::undirected(n, &edges);
    let farthest = |root| {
        let tree = g.dfs([root]);
        let mut distance = vec![0u64; n];
        for &v in &tree.preorder[1..] {
            let p = tree.parent[v].unwrap();
            distance[v] = distance[p] + edges[tree.parent_edge[v].unwrap()].2;
        }
        let v = (0..n).max_by_key(|&v| distance[v]).unwrap();
        (distance[v], v, tree)
    };
    let (_, x, _) = farthest(0);
    let (length, y, tree) = farthest(x);
    (length, tree.path_to(y).unwrap())
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let (length, path) = solve(&input);
    println!("{length} {}", path.len());
    println!(
        "{}",
        path.iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
}
```

### Nim

[`nim/examples/library_checker_tree_diameter.nim`](../../nim/examples/library_checker_tree_diameter.nim)

```nim
import competition
import std/strutils

proc solve(sc: Scanner) =
  let n = sc.nextInt
  let edges = (1 ..< n).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)).collect
  let g = Graph.undirected(n, edges)
  proc farthest(root: int): (int, int, Dfs) =
    let tree = g.dfs([root])
    var distance = newSeq[int](n)
    for v in tree.preorder.iter.skip(1):
      distance[v] = distance[tree.parent[v].get] + edges[tree.parentEdge[v].get][2]
    let v = (0 ..< n).iter.maxByKey(v => distance[v]).get
    (distance[v], v, tree)
  let (_, x, _) = farthest(0)
  let (length, y, tree) = farthest(x)
  let path = tree.pathTo(y).get
  echo length, " ", path.len
  echo path.join(" ")

solve(initScanner(stdin.readAll))
```
