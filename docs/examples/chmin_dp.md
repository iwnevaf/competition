# 階段を上る最小費用

自作の例題（問題 ID `chmin_dp`）

使うモジュール: [chmin・chmax](../modules/chmin-chmax/README.md)

## 問題文

$N$ 段の階段を、 $0$ 段目から $N$ 段目まで上る。1 回に 1 段か 2 段上り、 $i$ 段目（ $1 \le i \le N$ ）に着くたびに費用 $C_i$ がかかる。費用の合計の最小値を求める。

### 入力

```text
N
C_1 C_2 … C_N
```

$N = 0$ のとき、値の行はないか、空行になる。

### 出力

費用の合計の最小値を 1 行に出力する。

### 制約

- $0 \le N \le 2 \times 10^5$
- $0 \le C_i$ で、費用の総和は 64 ビット符号付き整数に収まる

## 考え方

$i$ 段目に着くまでの費用の最小値を $d_i$ とする。 $d_0 = 0$ で、 $i \ge 1$ では、最後に 1 段上る場合と 2 段上る場合の小さい方になる。

$$
d_i = \min_{\max(i - 2, 0) \le j < i} d_j + C_i
$$

$d_i$ を大きな値で初期化し、候補を `chmin` で順に試す。時間とメモリは $O(N)$ である。Rust では、同じ配列 `dp` を読みながら更新するので、マクロ `chmin!` を使う。

## 実装例

### Rust

[`examples/chmin_dp.rs`](../../examples/chmin_dp.rs)

```rust
use competition::chmin;

/// 1 段または 2 段ずつ進み、着地した段の費用の合計を最小化する。
fn solve(input: &str) -> u64 {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let mut dp = vec![u64::MAX; n + 1];
    dp[0] = 0;
    for i in 1..=n {
        let cost: u64 = tokens.next().unwrap().parse().unwrap();
        for j in i.saturating_sub(2)..i {
            chmin!(dp[i], dp[j] + cost);
        }
    }
    dp[n]
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}
```

### Nim

[`nim/examples/chmin_dp.nim`](../../nim/examples/chmin_dp.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let n = sc.nextInt
  var dp = @[0]
  for i in 1 .. n:
    let cost = sc.nextInt
    dp.add high(int)
    for j in max(i - 2, 0) ..< i: chmin(dp[i], dp[j] + cost)
  echo dp[n]

solve(initScanner(stdin.readAll))
```

## サンプル

### `long_jumps`

2 段上りで高い段を避ける。

入力

[`tests/problems/chmin_dp/long_jumps.in`](../../tests/problems/chmin_dp/long_jumps.in)

```text
5
9 1 9 1 9
```

出力

[`tests/problems/chmin_dp/long_jumps.out`](../../tests/problems/chmin_dp/long_jumps.out)

```text
11
```

### `single`

1 段だけ。

入力

[`tests/problems/chmin_dp/single.in`](../../tests/problems/chmin_dp/single.in)

```text
1
7
```

出力

[`tests/problems/chmin_dp/single.out`](../../tests/problems/chmin_dp/single.out)

```text
7
```

### `skip_expensive`

とても高い段を飛ばす。

入力

[`tests/problems/chmin_dp/skip_expensive.in`](../../tests/problems/chmin_dp/skip_expensive.in)

```text
4
1 100 1 1
```

出力

[`tests/problems/chmin_dp/skip_expensive.out`](../../tests/problems/chmin_dp/skip_expensive.out)

```text
3
```

### `tie`

同じ費用の上り方が複数ある。

入力

[`tests/problems/chmin_dp/tie.in`](../../tests/problems/chmin_dp/tie.in)

```text
3
2 2 2
```

出力

[`tests/problems/chmin_dp/tie.out`](../../tests/problems/chmin_dp/tie.out)

```text
4
```

### `zero_steps`

0 段。費用はかからない。

入力

[`tests/problems/chmin_dp/zero_steps.in`](../../tests/problems/chmin_dp/zero_steps.in)

```text
0
```

出力

[`tests/problems/chmin_dp/zero_steps.out`](../../tests/problems/chmin_dp/zero_steps.out)

```text
0
```
