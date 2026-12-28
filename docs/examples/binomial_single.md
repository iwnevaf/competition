# 大きい n の二項係数

> **未実装**

自作の例題（問題 ID `binomial_single`）

使うモジュール: [階乗の表と二項係数](../modules/factorial-table/README.md)、[素数を法とする有限体](../modules/prime-field/README.md)、[Scanner](../modules/scanner/README.md)

## 問題文

異なる $n$ 個の物から $k$ 個を選ぶ組合せの数を、998244353 で割った余りで求める。

### 入力

```text
n k
```

### 出力

答えを 1 行に出力する。

### 制約

- $0 \le k \le n \le 10^9$
- $\min(k, n - k) \le 2 \times 10^5$

## 考え方

$n$ が大きく、 $n$ までの階乗の表は作れない。 $n$ は法以上にもなるので、 $n!$ と逆元を使う式も成り立たない。 $r = \min(k, n - k)$ とすると、 $n (n-1) \cdots (n-r+1)$ を $r!$ で割れば答えになる。 $r$ は法より小さいので $r!$ には逆元がある。計算量は、法を $P$ として $O(r + \log P)$ 。

## 実装例

### Rust

```rust
use competition::{Fp, Scanner};

type Mint = Fp<998_244_353>;

fn solve(sc: &mut Scanner) -> Mint {
    let (n, k) = (sc.usize(), sc.usize());
    Mint::binomial(n, k)
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}
```

### Nim

```nim
import competition

type Mint = Fp[998244353]

proc solve(sc: Scanner) =
  let (n, k) = (sc.nextInt, sc.nextInt)
  echo Mint.binomial(n, k)

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

小さい値。

入力

```text
5 2
```

出力

```text
10
```

### `zero`

$n = 0$ 。

入力

```text
0 0
```

出力

```text
1
```

### `k_zero`

$n$ が上限で $k = 0$ 。

入力

```text
1000000000 0
```

出力

```text
1
```

### `k_equals_n`

$n$ が上限で $k = n$ 。 $n - k$ 回の計算で済む。

入力

```text
1000000000 1000000000
```

出力

```text
1
```

### `k_near_n`

$n - k = 2$ 。 $k$ は法以上で $k!$ に逆元がないので、 $n - k$ の側で計算する必要がある。

入力

```text
1000000000 999999998
```

出力

```text
856279802
```

### `n_p_minus_one`

$n$ が法の直前。答えは $-1$ の余りになる。

入力

```text
998244352 3
```

出力

```text
998244352
```

### `n_is_p`

$n$ が法と等しい。答えは法の倍数。

入力

```text
998244353 1
```

出力

```text
0
```

### `n_above_p`

$n$ が法を超える。答えは法の倍数。

入力

```text
998244354 2
```

出力

```text
0
```

### `upper`

$n$ と $k$ がどちらも上限。

入力

```text
1000000000 200000
```

出力

```text
70612468
```

### `upper_near_n`

$n$ と $n - k$ がどちらも上限。`upper` と対称で、同じ答えになる。

入力

```text
1000000000 999800000
```

出力

```text
70612468
```
