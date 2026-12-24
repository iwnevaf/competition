# 最も近い病院までの距離

自作の例題（問題 ID `dijkstra_distances`）

使うモジュール: [Dijkstra 法](../modules/dijkstra/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 個の町と、 $M$ 本の双方向の道路がある。町には $0$ から $N - 1$ の番号が付いている。 $i$ 番目の道路は町 $u_i$ と $v_i$ を結び、長さは $w_i$ である。

町 $h_0, \dots, h_{K-1}$ に病院がある。各町から最も近い病院までの道のりを求めよ。

### 入力

```text
N M K
h_0 … h_{K-1}
u_0 v_0 w_0
…
u_{M-1} v_{M-1} w_{M-1}
```

$K = 0$ のとき、病院の行はない。

### 出力

町 $0, 1, \dots, N - 1$ の答えを、1 行ずつ出力する。どの病院にも行けない町では `-1` を出力する。

### 制約

- $1 \le N \le 2 \cdot 10^5$
- $0 \le M \le 5 \cdot 10^5$
- $0 \le K \le N$
- $0 \le h_i, u_i, v_i < N$
- $0 \le w_i \le 10^9$
- 病院の町は重複することがある。同じ町を結ぶ道路や、同じ 2 町を結ぶ複数の道路があることもある。

## 考え方

道路は双方向なので、町から病院への距離は、病院から町への距離に等しい。すべての病院を始点として 1 回だけ探索すると、各町から最も近い病院までの距離が求まる。時間は $O((N + M) \log (N + M))$ 。

経路は使わないので、`dijkstra_distances` を使う。距離は最大で約 $2 \cdot 10^{14}$ になるので、64 ビット整数を使う。

## 実装例

### Rust

[`examples/dijkstra_distances.rs`](../../examples/dijkstra_distances.rs)

```rust
use competition::Graph;
use std::fmt::Write;

fn solve(input: &str) -> String {
    let mut tokens = input.split_whitespace();
    let mut read = || tokens.next().unwrap().parse::<usize>().unwrap();
    let (n, m) = (read(), read());
    let k = read();
    let hospitals: Vec<_> = (0..k).map(|_| read()).collect();
    let g = Graph::undirected(n, (0..m).map(|_| (read(), read(), read() as u64)));
    let mut out = String::new();
    for d in g.dijkstra_distances(hospitals) {
        match d {
            Some(d) => writeln!(out, "{d}").unwrap(),
            None => out.push_str("-1\n"),
        }
    }
    out
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&input));
}
```

### Nim

[`nim/examples/dijkstra_distances.nim`](../../nim/examples/dijkstra_distances.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, m, k) = (sc.nextInt, sc.nextInt, sc.nextInt)
  let hospitals = sc.ints(k)
  let g = Graph.undirected(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)))
  for d in g.dijkstraDistances(hospitals): stdout.writeLine d.orMinusOne

solve(initScanner(stdin.readAll))
```

## サンプル

### `above_u32`

距離が u32 を超える。

入力

[`tests/problems/dijkstra_distances/above_u32.in`](../../tests/problems/dijkstra_distances/above_u32.in)

```text
6 5 1
0
0 1 1000000000
1 2 1000000000
2 3 1000000000
3 4 1000000000
4 5 1000000000
```

出力

[`tests/problems/dijkstra_distances/above_u32.out`](../../tests/problems/dijkstra_distances/above_u32.out)

```text
0
1000000000
2000000000
3000000000
4000000000
5000000000
```

### `duplicate`

重複した始点。

入力

[`tests/problems/dijkstra_distances/duplicate.in`](../../tests/problems/dijkstra_distances/duplicate.in)

```text
2 1 2
1 1
0 1 4
```

出力

[`tests/problems/dijkstra_distances/duplicate.out`](../../tests/problems/dijkstra_distances/duplicate.out)

```text
4
0
```

### `empty`

始点なし。

入力

[`tests/problems/dijkstra_distances/empty.in`](../../tests/problems/dijkstra_distances/empty.in)

```text
2 0 0
```

出力

[`tests/problems/dijkstra_distances/empty.out`](../../tests/problems/dijkstra_distances/empty.out)

```text
-1
-1
```

### `mark_trap`

入れた時点で確定する誤りを検出する。

入力

[`tests/problems/dijkstra_distances/mark_trap.in`](../../tests/problems/dijkstra_distances/mark_trap.in)

```text
3 3 1
0
0 2 10
0 1 2
1 2 3
```

出力

[`tests/problems/dijkstra_distances/mark_trap.out`](../../tests/problems/dijkstra_distances/mark_trap.out)

```text
0
2
5
```

### `multiple`

複数始点。

入力

[`tests/problems/dijkstra_distances/multiple.in`](../../tests/problems/dijkstra_distances/multiple.in)

```text
6 5 2
0 4
0 1 5
1 2 2
2 3 1
3 4 3
2 5 4
```

出力

[`tests/problems/dijkstra_distances/multiple.out`](../../tests/problems/dijkstra_distances/multiple.out)

```text
0
5
4
3
0
8
```

### `unreachable_parallel`

並行辺・自己ループ・辺のある未到達の成分。

入力

[`tests/problems/dijkstra_distances/unreachable_parallel.in`](../../tests/problems/dijkstra_distances/unreachable_parallel.in)

```text
4 4 1
0
0 1 7
0 1 3
1 1 0
2 3 1
```

出力

[`tests/problems/dijkstra_distances/unreachable_parallel.out`](../../tests/problems/dijkstra_distances/unreachable_parallel.out)

```text
0
3
-1
-1
```

### `zero_weight`

重み 0 の辺。

入力

[`tests/problems/dijkstra_distances/zero_weight.in`](../../tests/problems/dijkstra_distances/zero_weight.in)

```text
3 2 1
0
0 1 0
1 2 0
```

出力

[`tests/problems/dijkstra_distances/zero_weight.out`](../../tests/problems/dijkstra_distances/zero_weight.out)

```text
0
0
0
```
