# 最短路の復元（辺の本数）

自作の例題（問題 ID `bfs_shortest_path`）

使うモジュール: [BFS](../modules/bfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点 $M$ 辺の無向グラフがある。頂点には $0$ から $N - 1$ の番号が付いている。頂点 $s$ から頂点 $t$ への、辺の本数が最小の経路を 1 つ求めよ。

### 入力

```text
N M s t
u_0 v_0
…
u_{M-1} v_{M-1}
```

### 出力

1 行目に経路の辺の本数 $L$ 、2 行目に経路の頂点 $s = x_0, x_1, \dots, x_L = t$ を空白区切りで出力する。到達できなければ、`-1` だけを出力する。

最短の経路が複数あれば、どれを出力してもよい。

### 制約

- $1 \le N \le 5 \cdot 10^5$
- $0 \le M \le 5 \cdot 10^5$
- $0 \le s, t, u_i, v_i < N$
- 自己ループと並行辺を含むことがある。

## 考え方

`bfs_to` は、距離 `dist` と、経路を返す `path` を持つ結果を返す。到達できなければ `None`・`none` になる。 $t$ の距離が決まった時点で探索を終えるので、全頂点を調べる `g.bfs([s]).path_to(t)` より速いことがある。時間は $O(N + M)$ 。

同じ始点から複数の目的地への経路が必要なら、`bfs` を 1 回だけ呼び、目的地ごとに `path_to` を使う。

## 実装例

### Rust

[`examples/bfs_shortest_path.rs`](../../examples/bfs_shortest_path.rs)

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
    let edges = (0..m).map(|_| (tokens.next().unwrap(), tokens.next().unwrap()));
    let g = Graph::undirected(n, edges);
    match g.bfs_to([s], t) {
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

[`nim/examples/bfs_shortest_path.nim`](../../nim/examples/bfs_shortest_path.nim)

```nim
import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, m, s, t) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
  let g = Graph.undirected(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt)))
  let goal = g.bfsTo([s], t)
  if goal.isNone: echo -1
  else:
    echo goal.get.dist
    echo goal.get.path.join(" ")

solve(initScanner(stdin.readAll))
```

## サンプル

出力例は、`bfs` が選ぶ経路である。

### `adjacent`

始点と終点を結ぶ 1 辺だけ。

入力

[`tests/problems/bfs_shortest_path/adjacent.in`](../../tests/problems/bfs_shortest_path/adjacent.in)

```text
2 1 0 1
0 1
```

出力

[`tests/problems/bfs_shortest_path/adjacent.out`](../../tests/problems/bfs_shortest_path/adjacent.out)

```text
1
0 1
```

### `cycle_shortcut`

入力順の DFS では長さ 3 の経路が先に見つかるが、終点には 1 辺で届く。

入力

[`tests/problems/bfs_shortest_path/cycle_shortcut.in`](../../tests/problems/bfs_shortest_path/cycle_shortcut.in)

```text
4 4 0 3
0 1
1 2
2 3
3 0
```

出力

[`tests/problems/bfs_shortest_path/cycle_shortcut.out`](../../tests/problems/bfs_shortest_path/cycle_shortcut.out)

```text
1
0 3
```

### `deep_tie`

頂点 5 の隣接順は 3、4 だが、キューから先に取り出す 4 が親になる。

入力

[`tests/problems/bfs_shortest_path/deep_tie.in`](../../tests/problems/bfs_shortest_path/deep_tie.in)

```text
6 6 0 5
0 1
0 2
2 3
1 4
3 5
4 5
```

出力

[`tests/problems/bfs_shortest_path/deep_tie.out`](../../tests/problems/bfs_shortest_path/deep_tie.out)

```text
3
0 1 4 5
```

### `lifo_trap`

スタックで 2 から先に進むと、長さ 3 の経路で終点の親が決まってしまう。

入力

[`tests/problems/bfs_shortest_path/lifo_trap.in`](../../tests/problems/bfs_shortest_path/lifo_trap.in)

```text
5 5 0 4
0 1
0 2
2 3
3 4
1 4
```

出力

[`tests/problems/bfs_shortest_path/lifo_trap.out`](../../tests/problems/bfs_shortest_path/lifo_trap.out)

```text
2
0 1 4
```

### `long_path`

パスの端から端（辺が逆順）。

入力

[`tests/problems/bfs_shortest_path/long_path.in`](../../tests/problems/bfs_shortest_path/long_path.in)

```text
4 3 3 0
2 3
1 2
0 1
```

出力

[`tests/problems/bfs_shortest_path/long_path.out`](../../tests/problems/bfs_shortest_path/long_path.out)

```text
3
3 2 1 0
```

### `middle_shortcut`

始点からの 3 本の分岐のうち中央だけが最短。先頭と末尾のどちらから深く進んでも遠回りになる。

入力

[`tests/problems/bfs_shortest_path/middle_shortcut.in`](../../tests/problems/bfs_shortest_path/middle_shortcut.in)

```text
7 8 0 6
0 1
0 2
0 3
1 4
4 6
2 6
3 5
5 6
```

出力

[`tests/problems/bfs_shortest_path/middle_shortcut.out`](../../tests/problems/bfs_shortest_path/middle_shortcut.out)

```text
2
0 2 6
```

### `same`

$s = t$。

入力

[`tests/problems/bfs_shortest_path/same.in`](../../tests/problems/bfs_shortest_path/same.in)

```text
2 0 1 1
```

出力

[`tests/problems/bfs_shortest_path/same.out`](../../tests/problems/bfs_shortest_path/same.out)

```text
0
1
```

### `same_self_loop`

始点と終点が同じときは自己ループを通らない。

入力

[`tests/problems/bfs_shortest_path/same_self_loop.in`](../../tests/problems/bfs_shortest_path/same_self_loop.in)

```text
2 2 0 0
0 0
0 1
```

出力

[`tests/problems/bfs_shortest_path/same_self_loop.out`](../../tests/problems/bfs_shortest_path/same_self_loop.out)

```text
0
0
```

### `self_loop_parallel`

自己ループと並行辺を通らない。

入力

[`tests/problems/bfs_shortest_path/self_loop_parallel.in`](../../tests/problems/bfs_shortest_path/self_loop_parallel.in)

```text
3 4 0 2
0 0
0 1
0 1
1 2
```

出力

[`tests/problems/bfs_shortest_path/self_loop_parallel.out`](../../tests/problems/bfs_shortest_path/self_loop_parallel.out)

```text
2
0 1 2
```

### `single_vertex`

頂点 1 個・辺なし。

入力

[`tests/problems/bfs_shortest_path/single_vertex.in`](../../tests/problems/bfs_shortest_path/single_vertex.in)

```text
1 0 0 0
```

出力

[`tests/problems/bfs_shortest_path/single_vertex.out`](../../tests/problems/bfs_shortest_path/single_vertex.out)

```text
0
0
```

### `tie`

同じ長さの経路が複数（`edges(0)` で先の 1 を通る）。

入力

[`tests/problems/bfs_shortest_path/tie.in`](../../tests/problems/bfs_shortest_path/tie.in)

```text
5 5 0 4
0 1
0 2
1 3
2 3
3 4
```

出力

[`tests/problems/bfs_shortest_path/tie.out`](../../tests/problems/bfs_shortest_path/tie.out)

```text
3
0 1 3 4
```

### `tie_swapped`

辺の順を入れ替えると 2 を通る。

入力

[`tests/problems/bfs_shortest_path/tie_swapped.in`](../../tests/problems/bfs_shortest_path/tie_swapped.in)

```text
5 5 0 4
0 2
0 1
1 3
2 3
3 4
```

出力

[`tests/problems/bfs_shortest_path/tie_swapped.out`](../../tests/problems/bfs_shortest_path/tie_swapped.out)

```text
3
0 2 3 4
```

### `unreachable`

到達不能。

入力

[`tests/problems/bfs_shortest_path/unreachable.in`](../../tests/problems/bfs_shortest_path/unreachable.in)

```text
3 1 0 2
0 1
```

出力

[`tests/problems/bfs_shortest_path/unreachable.out`](../../tests/problems/bfs_shortest_path/unreachable.out)

```text
-1
```

### `unreachable_component`

終点に辺があっても、始点と別の連結成分にある。

入力

[`tests/problems/bfs_shortest_path/unreachable_component.in`](../../tests/problems/bfs_shortest_path/unreachable_component.in)

```text
4 2 0 3
0 1
2 3
```

出力

[`tests/problems/bfs_shortest_path/unreachable_component.out`](../../tests/problems/bfs_shortest_path/unreachable_component.out)

```text
-1
```
