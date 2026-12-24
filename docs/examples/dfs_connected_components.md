# 連結成分の列挙

自作の例題（問題 ID `dfs_connected_components`）

使うモジュール: [DFS](../modules/dfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点 $M$ 辺の無向グラフがある。頂点には $0$ から $N - 1$ の番号が付いている。連結成分をすべて求めよ。

### 入力

```text
N M
u_0 v_0
…
u_{M-1} v_{M-1}
```

### 出力

1 行目に連結成分の個数 $K$ を出力する。続く $K$ 行に、各成分の頂点数と、頂点の番号の昇順の列を空白区切りで出力する。成分は、最も小さい頂点の番号の昇順に並べる。

### 制約

- $1 \le N \le 5 \cdot 10^5$
- $0 \le M \le 5 \cdot 10^5$
- $0 \le u_i, v_i < N$
- 自己ループと並行辺を含むことがある。

## 考え方

すべての頂点を根の候補として `dfs` を呼ぶ。1 つの成分の頂点は `preorder` で連続し、その先頭が根（`parent` が `None`・`none` の頂点）になるので、根が現れるたびに新しい成分を始める。候補を番号の昇順に渡すため、成分は最も小さい頂点の順に並ぶ。

成分の中の頂点は訪れた順に並ぶので、整列してから出力する。時間は $O(N \log N + M)$ 。

成分の個数や大きさだけなら、[Union Find](../modules/union-find/README.md) でも求められる。

## 実装例

### Rust

[`examples/dfs_connected_components.rs`](../../examples/dfs_connected_components.rs)

```rust
use competition::Graph;
use std::io::{self, Write};

fn solve(input: &str) -> Vec<Vec<usize>> {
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
    let mut components: Vec<Vec<usize>> = vec![];
    for v in tree.preorder {
        if tree.parent[v].is_none() {
            components.push(vec![]);
        }
        components.last_mut().unwrap().push(v);
    }
    for component in &mut components {
        component.sort_unstable();
    }
    components
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let components = solve(&input);
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{}", components.len())?;
    for group in components {
        write!(out, "{}", group.len())?;
        for v in group {
            write!(out, " {v}")?;
        }
        writeln!(out)?;
    }
    out.flush()
}
```

### Nim

[`nim/examples/dfs_connected_components.nim`](../../nim/examples/dfs_connected_components.nim)

```nim
import competition
import std/[algorithm, strutils]

proc solve(sc: Scanner) =
  let (n, m) = (sc.nextInt, sc.nextInt)
  let g = Graph.undirected(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt)))
  let tree = g.dfs(0 ..< n)
  var components: seq[seq[int]]
  for v in tree.preorder:
    if tree.parent[v].isNone: components.add @[]
    components[^1].add v
  stdout.writeLine components.len
  for c in components: stdout.writeLine c.len, " ", c.sorted.join(" ")

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

孤立点・自己ループだけの頂点。

入力

[`tests/problems/dfs_connected_components/basic.in`](../../tests/problems/dfs_connected_components/basic.in)

```text
5 3
0 3
3 4
1 1
```

出力

[`tests/problems/dfs_connected_components/basic.out`](../../tests/problems/dfs_connected_components/basic.out)

```text
3
3 0 3 4
1 1
1 2
```

### `all_isolated`

すべて孤立点。

入力

[`tests/problems/dfs_connected_components/all_isolated.in`](../../tests/problems/dfs_connected_components/all_isolated.in)

```text
3 0
```

出力

[`tests/problems/dfs_connected_components/all_isolated.out`](../../tests/problems/dfs_connected_components/all_isolated.out)

```text
3
1 0
1 1
1 2
```

### `cycle`

閉路と別の成分を含む。

入力

[`tests/problems/dfs_connected_components/cycle.in`](../../tests/problems/dfs_connected_components/cycle.in)

```text
5 4
0 2
2 4
4 0
3 1
```

出力

[`tests/problems/dfs_connected_components/cycle.out`](../../tests/problems/dfs_connected_components/cycle.out)

```text
2
3 0 2 4
2 1 3
```

### `interleaved`

複数の成分の頂点番号が入り交じり、辺の入力順と成分の出力順が異なる。

入力

[`tests/problems/dfs_connected_components/interleaved.in`](../../tests/problems/dfs_connected_components/interleaved.in)

```text
7 4
5 2
4 1
6 0
3 6
```

出力

[`tests/problems/dfs_connected_components/interleaved.out`](../../tests/problems/dfs_connected_components/interleaved.out)

```text
3
3 0 3 6
2 1 4
2 2 5
```

### `larger_later`

孤立点 0、1 に続いて、頂点数が多い成分を出力する。

入力

[`tests/problems/dfs_connected_components/larger_later.in`](../../tests/problems/dfs_connected_components/larger_later.in)

```text
4 1
2 3
```

出力

[`tests/problems/dfs_connected_components/larger_later.out`](../../tests/problems/dfs_connected_components/larger_later.out)

```text
3
1 0
1 1
2 2 3
```

### `middle_largest`

孤立点がなく、最小の頂点の順に並べると成分の大きさが 2、4、3 になる。

入力

[`tests/problems/dfs_connected_components/middle_largest.in`](../../tests/problems/dfs_connected_components/middle_largest.in)

```text
9 6
2 5
6 1
7 2
4 6
8 0
3 1
```

出力

[`tests/problems/dfs_connected_components/middle_largest.out`](../../tests/problems/dfs_connected_components/middle_largest.out)

```text
3
2 0 8
4 1 3 4 6
3 2 5 7
```

### `parallel`

並行辺。

入力

[`tests/problems/dfs_connected_components/parallel.in`](../../tests/problems/dfs_connected_components/parallel.in)

```text
2 2
0 1
0 1
```

出力

[`tests/problems/dfs_connected_components/parallel.out`](../../tests/problems/dfs_connected_components/parallel.out)

```text
1
2 0 1
```

### `single`

頂点 1 個。

入力

[`tests/problems/dfs_connected_components/single.in`](../../tests/problems/dfs_connected_components/single.in)

```text
1 0
```

出力

[`tests/problems/dfs_connected_components/single.out`](../../tests/problems/dfs_connected_components/single.out)

```text
1
1 0
```

### `unsorted`

訪問順と昇順が違う成分。

入力

[`tests/problems/dfs_connected_components/unsorted.in`](../../tests/problems/dfs_connected_components/unsorted.in)

```text
6 3
5 0
4 2
2 5
```

出力

[`tests/problems/dfs_connected_components/unsorted.out`](../../tests/problems/dfs_connected_components/unsorted.out)

```text
3
4 0 2 4 5
1 1
1 3
```
