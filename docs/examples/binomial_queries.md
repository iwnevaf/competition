# 多数の二項係数

> **未実装**

自作の例題（問題 ID `binomial_queries`）

使うモジュール: [階乗の表と二項係数](../modules/factorial-table/README.md)、[素数を法とする有限体](../modules/prime-field/README.md)、[Scanner](../modules/scanner/README.md)

## 問題文

$Q$ 個の整数の組 $(n_i, k_i)$ について、異なる $n_i$ 個の物から $k_i$ 個を選ぶ組合せの数を、998244353 で割った余りで求める。 $k_i > n_i$ のときは $0$ とする。

### 入力

```text
Q
n_1 k_1
⋮
n_Q k_Q
```

### 出力

組ごとに 1 行で、入力の順に答えを出力する。

### 制約

- $1 \le Q \le 2 \times 10^5$
- $0 \le n_i, k_i \le 10^6$

## 考え方

$n_i$ の上限 $10^6$ は法より小さいので、 $10^6$ までの階乗とその逆元の表を 1 度だけ作る。1 個の答えは 2 回の乗算で求まる。表の上限を $N = 10^6$ 、法を $P$ とすると、全体で $O(N + \log P + Q)$ になる。

## 実装例

### Rust

```rust
use competition::{Fp, Scanner};
use std::fmt::Write;

type Mint = Fp<998_244_353>;

fn solve(sc: &mut Scanner) -> String {
    let q = sc.usize();
    let table = Mint::factorial_table(1_000_000);

    let mut output = String::new();
    for _ in 0..q {
        let (n, k) = (sc.usize(), sc.usize());
        writeln!(output, "{}", table.binomial(n, k)).unwrap();
    }
    output
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&mut Scanner::new(input)));
}
```

### Nim

```nim
import competition

type Mint = Fp[998244353]

proc solve(sc: Scanner) =
  let q = sc.nextInt
  let table = Mint.factorialTable(1_000_000)
  for _ in 0 ..< q:
    let (n, k) = (sc.nextInt, sc.nextInt)
    echo table.binomial(n, k)

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

小さい値。

入力

```text
4
5 2
4 2
10 3
6 6
```

出力

```text
10
6
120
1
```

### `zero`

$n = 0$ と $k = 0$ の組み合わせ。

入力

```text
4
0 0
0 1
1 0
1 1
```

出力

```text
1
0
1
1
```

### `k_greater`

$k > n$ 。 $k$ だけが上限の場合を含む。

入力

```text
3
3 4
3 1000000
999999 1000000
```

出力

```text
0
0
0
```

### `edges`

$k = 0, 1, n - 1, n, n + 1$ 。

入力

```text
5
7 0
7 1
7 6
7 7
7 8
```

出力

```text
1
7
7
1
0
```

### `symmetric`

$k$ と $n - k$ で答えが一致する。

入力

```text
2
30 13
30 17
```

出力

```text
119759850
119759850
```

### `wrap`

答えが法を超える境目の付近と、桁の大きい値。

入力

```text
4
32 16
33 16
34 17
100 50
```

出力

```text
601080390
168558757
337117514
198626801
```

### `upper`

$n$ が表の上限ちょうど。

入力

```text
5
1000000 0
1000000 1
1000000 500000
1000000 999999
1000000 1000000
```

出力

```text
1
1000000
666172069
1000000
1
```
