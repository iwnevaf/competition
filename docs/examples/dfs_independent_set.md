# 木の最大重み独立集合

自作の例題（問題 ID `dfs_independent_set`）

使うモジュール: [DFS](../modules/dfs/README.md)、[グラフ](../modules/graph/README.md)

## 問題文

$N$ 頂点の木がある。頂点には $0$ から $N - 1$ の番号が付いていて、頂点 $i$ は重み $w_i$ を持つ。どの 2 頂点も辺で結ばれていない頂点の集合について、重みの和の最大値を求めよ。

### 制約

- $1 \le N \le 5 \cdot 10^5$
- $0 \le u_i, v_i < N$
- 与えられるグラフは木である。
- $0 \le w_i \le 10^9$

### 入力

```text
N
w_0 … w_{N-1}
u_0 v_0
…
u_{N-2} v_{N-2}
```

### 出力

答えを出力する。

## 考え方

頂点 $0$ を根とし、頂点 $v$ の部分木について、 $v$ を選ばないときの最大値 $f_0(v)$ と、選ぶときの最大値 $f_1(v)$ を求める。

$$
f_0(v) = \sum_{c \text{ は } v \text{ の子}} \max(f_0(c), f_1(c)), \qquad
f_1(v) = w_v + \sum_{c \text{ は } v \text{ の子}} f_0(c)
$$

`postorder` の順に、頂点の値を親へ加えていけば、子の値がそろってから使える。答えは $\max(f_0(0), f_1(0))$ 。時間は $O(N)$ 。和は最大で $5 \cdot 10^{14}$ になるので、64 ビット整数を使う。

## 実装例

### Rust

[`examples/dfs_independent_set.rs`](../../examples/dfs_independent_set.rs)

```rust
use competition::Graph;

fn solve(input: &str) -> u64 {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let mut dp: Vec<_> = tokens
        .by_ref()
        .take(n)
        .map(|w| (0u64, w.parse::<u64>().unwrap()))
        .collect();
    let edges = (1..n).map(|_| {
        (
            tokens.next().unwrap().parse::<usize>().unwrap(),
            tokens.next().unwrap().parse::<usize>().unwrap(),
        )
    });
    let tree = Graph::undirected(n, edges).dfs([0]);
    for v in tree.postorder {
        if let Some(p) = tree.parent[v] {
            let (skip, take) = dp[v];
            dp[p].0 += skip.max(take);
            dp[p].1 += skip;
        }
    }
    dp[0].0.max(dp[0].1)
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
```

### Nim

[`nim/examples/dfs_independent_set.nim`](../../nim/examples/dfs_independent_set.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let n = sc.nextInt
  var dp = sc.readSeq(n, s => (skip: 0, take: s.nextInt))
  let tree = Graph.undirected(n, (1 ..< n).iter.map(_ => (sc.nextInt, sc.nextInt))).dfs([0])
  for v in tree.postorder:
    if tree.parent[v].isSome:
      let p = tree.parent[v].get
      dp[p].skip += max(dp[v].skip, dp[v].take)
      dp[p].take += dp[v].skip
  echo max(dp[0].skip, dp[0].take)

solve(initScanner(stdin.readAll))
```

## サンプル

### `above_u32`

葉の重みの和が符号なし 32 ビットを超える。

入力

[`tests/problems/dfs_independent_set/above_u32.in`](../../tests/problems/dfs_independent_set/above_u32.in)

```text
6
1000000000 1000000000 1000000000 1000000000 1000000000 1000000000
0 1
2 0
3 0
0 4
5 0
```

出力

[`tests/problems/dfs_independent_set/above_u32.out`](../../tests/problems/dfs_independent_set/above_u32.out)

```text
5000000000
```

### `above_u32_path`

パス上の頂点 0、2、4、6、8 を選ぶと和が符号なし 32 ビットを超える。

入力

[`tests/problems/dfs_independent_set/above_u32_path.in`](../../tests/problems/dfs_independent_set/above_u32_path.in)

```text
9
1000000000 1000000000 1000000000 1000000000 1000000000 1000000000 1000000000 1000000000 1000000000
0 1
1 2
2 3
3 4
4 5
5 6
6 7
7 8
```

出力

[`tests/problems/dfs_independent_set/above_u32_path.out`](../../tests/problems/dfs_independent_set/above_u32_path.out)

```text
5000000000
```

### `alternate`

端だけ・中央だけのどちらも最適でない。

入力

[`tests/problems/dfs_independent_set/alternate.in`](../../tests/problems/dfs_independent_set/alternate.in)

```text
5
5 1 1 5 1
0 1
1 2
2 3
3 4
```

出力

[`tests/problems/dfs_independent_set/alternate.out`](../../tests/problems/dfs_independent_set/alternate.out)

```text
10
```

### `overflow`

和が符号付き 32 ビットを超える。

入力

[`tests/problems/dfs_independent_set/overflow.in`](../../tests/problems/dfs_independent_set/overflow.in)

```text
5
1000000000 1000000000 1000000000 1000000000 1000000000
0 1
1 2
2 3
3 4
```

出力

[`tests/problems/dfs_independent_set/overflow.out`](../../tests/problems/dfs_independent_set/overflow.out)

```text
3000000000
```

### `path3`

中央だけを選ぶ。

入力

[`tests/problems/dfs_independent_set/path3.in`](../../tests/problems/dfs_independent_set/path3.in)

```text
3
1 10 1
0 1
1 2
```

出力

[`tests/problems/dfs_independent_set/path3.out`](../../tests/problems/dfs_independent_set/path3.out)

```text
10
```

### `path4`

両端を選ぶ。

入力

[`tests/problems/dfs_independent_set/path4.in`](../../tests/problems/dfs_independent_set/path4.in)

```text
4
3 2 2 3
0 1
1 2
2 3
```

出力

[`tests/problems/dfs_independent_set/path4.out`](../../tests/problems/dfs_independent_set/path4.out)

```text
6
```

### `single`

頂点 1 個。

入力

[`tests/problems/dfs_independent_set/single.in`](../../tests/problems/dfs_independent_set/single.in)

```text
1
5
```

出力

[`tests/problems/dfs_independent_set/single.out`](../../tests/problems/dfs_independent_set/single.out)

```text
5
```

### `skip_heaviest`

最大の頂点を選ぶより、両隣を選ぶ方が重い。

入力

[`tests/problems/dfs_independent_set/skip_heaviest.in`](../../tests/problems/dfs_independent_set/skip_heaviest.in)

```text
3
6 10 6
1 0
1 2
```

出力

[`tests/problems/dfs_independent_set/skip_heaviest.out`](../../tests/problems/dfs_independent_set/skip_heaviest.out)

```text
12
```

### `star`

葉をすべて選ぶ。

入力

[`tests/problems/dfs_independent_set/star.in`](../../tests/problems/dfs_independent_set/star.in)

```text
4
10 4 4 4
0 1
0 2
0 3
```

出力

[`tests/problems/dfs_independent_set/star.out`](../../tests/problems/dfs_independent_set/star.out)

```text
12
```

### `unordered`

辺が親子の順に並んでいない木。

入力

[`tests/problems/dfs_independent_set/unordered.in`](../../tests/problems/dfs_independent_set/unordered.in)

```text
6
1 2 3 4 5 6
3 5
0 1
1 3
1 4
0 2
```

出力

[`tests/problems/dfs_independent_set/unordered.out`](../../tests/problems/dfs_independent_set/unordered.out)

```text
14
```

### `zeros`

重みがすべて 0。

入力

[`tests/problems/dfs_independent_set/zeros.in`](../../tests/problems/dfs_independent_set/zeros.in)

```text
2
0 0
0 1
```

出力

[`tests/problems/dfs_independent_set/zeros.out`](../../tests/problems/dfs_independent_set/zeros.out)

```text
0
```
