# 部分木の大きさ

自作の例題（問題 ID `dfs_subtree_size`）

使うモジュール: [DFS](../modules/dfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点の木がある。頂点には $0$ から $N - 1$ の番号が付いている。頂点 $r$ を根としたとき、各頂点を根とする部分木の頂点数を求めよ。

### 入力

```text
N r
u_0 v_0
…
u_{N-2} v_{N-2}
```

### 出力

頂点 $0, 1, \dots, N - 1$ の答えを、空白区切りで 1 行に出力する。

### 制約

- $1 \le N \le 5 \cdot 10^5$
- $0 \le u_i, v_i < N$
- 与えられるグラフは木である。
- $0 \le r < N$

## 考え方

各頂点の値を $1$ とし、`postorder` の順に、頂点の値を親の値へ加える。帰りがけ順では子が親より先に来るので、加えるときには部分木の大きさが決まっている。時間は $O(N)$ 。

## 実装例

### Rust

[`examples/dfs_subtree_size.rs`](../../examples/dfs_subtree_size.rs)

```rust
use competition::{Graph, dfs};

fn solve(input: &str) -> Vec<usize> {
    let mut tokens = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let root = tokens.next().unwrap();
    let g = Graph::undirected(
        n,
        (1..n).map(|_| (tokens.next().unwrap(), tokens.next().unwrap())),
    );
    let tree = dfs(&g, [root]);
    let mut size = vec![1; n];
    for v in tree.postorder {
        if let Some(p) = tree.parent[v] {
            size[p] += size[v];
        }
    }
    size
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!(
        "{}",
        solve(&input)
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
}
```

### Nim

[`nim/examples/dfs_subtree_size.nim`](../../nim/examples/dfs_subtree_size.nim)

```nim
import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, root) = (sc.nextInt, sc.nextInt)
  let tree = Graph.undirected(n, (1 ..< n).iter.map(_ => (sc.nextInt, sc.nextInt))).dfs([root])
  var size = repeat(1).take(n).collect
  for v in tree.postorder:
    if tree.parent[v].isSome: size[tree.parent[v].get] += size[v]
  echo size.join(" ")

solve(initScanner(stdin.readAll))
```

## サンプル

### `leaf_root`

星形の葉を根にして、中心の部分木から根を除く。

入力

[`tests/problems/dfs_subtree_size/leaf_root.in`](../../tests/problems/dfs_subtree_size/leaf_root.in)

```text
5 2
1 0
1 2
1 3
4 1
```

出力

[`tests/problems/dfs_subtree_size/leaf_root.out`](../../tests/problems/dfs_subtree_size/leaf_root.out)

```text
1 4 5 1 1
```

### `path_end_root`

根がパスの端（反対側）。

入力

[`tests/problems/dfs_subtree_size/path_end_root.in`](../../tests/problems/dfs_subtree_size/path_end_root.in)

```text
4 3
0 1
1 2
2 3
```

出力

[`tests/problems/dfs_subtree_size/path_end_root.out`](../../tests/problems/dfs_subtree_size/path_end_root.out)

```text
1 2 3 4
```

### `path_mid_root`

根がパスの途中。

入力

[`tests/problems/dfs_subtree_size/path_mid_root.in`](../../tests/problems/dfs_subtree_size/path_mid_root.in)

```text
4 2
0 1
1 2
2 3
```

出力

[`tests/problems/dfs_subtree_size/path_mid_root.out`](../../tests/problems/dfs_subtree_size/path_mid_root.out)

```text
1 2 4 1
```

### `single`

頂点 1 個。

入力

[`tests/problems/dfs_subtree_size/single.in`](../../tests/problems/dfs_subtree_size/single.in)

```text
1 0
```

出力

[`tests/problems/dfs_subtree_size/single.out`](../../tests/problems/dfs_subtree_size/single.out)

```text
1
```

### `star`

星形。

入力

[`tests/problems/dfs_subtree_size/star.in`](../../tests/problems/dfs_subtree_size/star.in)

```text
4 0
0 1
0 2
0 3
```

出力

[`tests/problems/dfs_subtree_size/star.out`](../../tests/problems/dfs_subtree_size/star.out)

```text
4 1 1 1
```

### `two`

頂点 2 個。

入力

[`tests/problems/dfs_subtree_size/two.in`](../../tests/problems/dfs_subtree_size/two.in)

```text
2 1
0 1
```

出力

[`tests/problems/dfs_subtree_size/two.out`](../../tests/problems/dfs_subtree_size/two.out)

```text
1 2
```

### `unordered`

辺が根から順に並んでいない。

入力

[`tests/problems/dfs_subtree_size/unordered.in`](../../tests/problems/dfs_subtree_size/unordered.in)

```text
6 0
3 5
0 1
1 3
1 4
0 2
```

出力

[`tests/problems/dfs_subtree_size/unordered.out`](../../tests/problems/dfs_subtree_size/unordered.out)

```text
6 4 1 2 1 1
```

### `zigzag`

パス上の頂点番号が増減し、辺の向きも混在する。

入力

[`tests/problems/dfs_subtree_size/zigzag.in`](../../tests/problems/dfs_subtree_size/zigzag.in)

```text
5 1
3 1
3 0
4 0
4 2
```

出力

[`tests/problems/dfs_subtree_size/zigzag.out`](../../tests/problems/dfs_subtree_size/zigzag.out)

```text
3 5 1 4 2
```
