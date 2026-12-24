# 1 点への最小の運賃

自作の例題（問題 ID `dijkstra_distance`）

使うモジュール: [Dijkstra 法](../modules/dijkstra/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 個の町と、 $M$ 本の一方通行の道路がある。町には $0$ から $N - 1$ の番号が付いている。 $i$ 番目の道路は、町 $u_i$ から $v_i$ へ向かい、運賃は $w_i$ である。町 $s$ から町 $t$ へ行くときの、運賃の合計の最小値を求めよ。

### 入力

```text
N M s t
u_0 v_0 w_0
…
u_{M-1} v_{M-1} w_{M-1}
```

### 出力

答えを出力する。行けなければ `-1` を出力する。

### 制約

- $1 \le N \le 2 \cdot 10^5$
- $0 \le M \le 5 \cdot 10^5$
- $0 \le s, t, u_i, v_i < N$
- $0 \le w_i \le 10^9$
- 同じ町を結ぶ道路や、同じ 2 町を結ぶ複数の道路があることもある。

## 考え方

1 点への距離だけが必要なので、`dijkstra_distance` を使う。 $t$ の距離が決まった時点で探索を終える。最悪の時間は $O((N + M) \log (N + M))$ 。

## 実装例

### Rust

[`examples/dijkstra_distance.rs`](../../examples/dijkstra_distance.rs)

```rust
use competition::Graph;

fn solve(input: &str) -> String {
    let mut tokens = input.split_whitespace();
    let mut read = || tokens.next().unwrap().parse::<usize>().unwrap();
    let (n, m) = (read(), read());
    let (s, t) = (read(), read());
    let g = Graph::directed(n, (0..m).map(|_| (read(), read(), read() as u64)));
    g.dijkstra_distance([s], t)
        .map_or_else(|| "-1".to_string(), |x| x.to_string())
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
```

### Nim

[`nim/examples/dijkstra_distance.nim`](../../nim/examples/dijkstra_distance.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, m, s, t) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
  let g = Graph.directed(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)))
  echo g.dijkstraDistance([s], t).orMinusOne

solve(initScanner(stdin.readAll))
```

## サンプル

### `above_u32`

距離が u32 を超える。

入力

[`tests/problems/dijkstra_distance/above_u32.in`](../../tests/problems/dijkstra_distance/above_u32.in)

```text
6 5 0 5
0 1 1000000000
1 2 1000000000
2 3 1000000000
3 4 1000000000
4 5 1000000000
```

出力

[`tests/problems/dijkstra_distance/above_u32.out`](../../tests/problems/dijkstra_distance/above_u32.out)

```text
5000000000
```

### `greedy_trap`

貪欲法の誤りを検出する。

入力

[`tests/problems/dijkstra_distance/greedy_trap.in`](../../tests/problems/dijkstra_distance/greedy_trap.in)

```text
4 4 0 3
0 1 1
1 3 100
0 2 2
2 3 2
```

出力

[`tests/problems/dijkstra_distance/greedy_trap.out`](../../tests/problems/dijkstra_distance/greedy_trap.out)

```text
4
```

### `improve`

初回発見後に改善。

入力

[`tests/problems/dijkstra_distance/improve.in`](../../tests/problems/dijkstra_distance/improve.in)

```text
3 3 0 2
0 2 10
0 1 2
1 2 3
```

出力

[`tests/problems/dijkstra_distance/improve.out`](../../tests/problems/dijkstra_distance/improve.out)

```text
5
```

### `parallel_self_loop`

自己ループと、重みの違う並行辺。

入力

[`tests/problems/dijkstra_distance/parallel_self_loop.in`](../../tests/problems/dijkstra_distance/parallel_self_loop.in)

```text
2 3 0 1
0 0 0
0 1 7
0 1 3
```

出力

[`tests/problems/dijkstra_distance/parallel_self_loop.out`](../../tests/problems/dijkstra_distance/parallel_self_loop.out)

```text
3
```

### `same`

始点と終点が同じ。

入力

[`tests/problems/dijkstra_distance/same.in`](../../tests/problems/dijkstra_distance/same.in)

```text
1 0 0 0
```

出力

[`tests/problems/dijkstra_distance/same.out`](../../tests/problems/dijkstra_distance/same.out)

```text
0
```

### `target_out_only`

ゴールから出る辺しかない。

入力

[`tests/problems/dijkstra_distance/target_out_only.in`](../../tests/problems/dijkstra_distance/target_out_only.in)

```text
3 2 0 2
0 1 1
2 0 1
```

出力

[`tests/problems/dijkstra_distance/target_out_only.out`](../../tests/problems/dijkstra_distance/target_out_only.out)

```text
-1
```

### `unreachable`

逆向き。

入力

[`tests/problems/dijkstra_distance/unreachable.in`](../../tests/problems/dijkstra_distance/unreachable.in)

```text
2 1 1 0
0 1 0
```

出力

[`tests/problems/dijkstra_distance/unreachable.out`](../../tests/problems/dijkstra_distance/unreachable.out)

```text
-1
```

### `zero_cycle`

重み 0 の閉路。

入力

[`tests/problems/dijkstra_distance/zero_cycle.in`](../../tests/problems/dijkstra_distance/zero_cycle.in)

```text
4 4 0 3
0 1 0
1 2 0
2 0 0
2 3 5
```

出力

[`tests/problems/dijkstra_distance/zero_cycle.out`](../../tests/problems/dijkstra_distance/zero_cycle.out)

```text
5
```

### `zero_weight`

重み 0 の辺。

入力

[`tests/problems/dijkstra_distance/zero_weight.in`](../../tests/problems/dijkstra_distance/zero_weight.in)

```text
3 2 0 2
0 1 0
1 2 0
```

出力

[`tests/problems/dijkstra_distance/zero_weight.out`](../../tests/problems/dijkstra_distance/zero_weight.out)

```text
0
```
