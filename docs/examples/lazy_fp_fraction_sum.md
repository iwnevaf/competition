# 分数の和（剰余）

> **未実装**

自作の例題（問題 ID `lazy_fp_fraction_sum`）

使うモジュール: [遅延評価する有限体](../modules/lazy-prime-field/README.md)、[素数を法とする有限体](../modules/prime-field/README.md)、[Scanner](../modules/scanner/README.md)

## 問題文

$N$ 個の分数 $\frac{a_i}{b_i}$ の和を、 $P = 998244353$ で割った余りで求める。

余りは、 $y b_i \equiv a_i \pmod P$ となる $y$ を $\frac{a_i}{b_i}$ の値とみなして計算する。

### 入力

```text
N
a_1 b_1
...
a_N b_N
```

### 出力

答えを $0$ 以上 $P$ 未満の整数で 1 行に出力する。

### 制約

- $1 \le N \le 5 \times 10^5$
- $0 \le a_i < P$
- $1 \le b_i < P$

## 考え方

`Fp` で書くと、 $N$ 回の除算のたびに逆元を計算するので $O(N \log P)$ になる。`LazyFp` は除算を分母への乗算で済ませ、出力するときに 1 回だけ逆元を計算するので、 $O(N + \log P)$ になる。別名 `Mint` を `Fp` に変えても、同じ答えになる。

## 実装例

### Rust

```rust
use competition::{LazyFp, Scanner};

type Mint = LazyFp<998_244_353>;

fn solve(sc: &mut Scanner) -> Mint {
    let n = sc.usize();
    (0..n).map(|_| sc.read::<Mint>() / sc.read::<Mint>()).sum()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}
```

### Nim

```nim
import competition

type Mint = LazyFp[998244353]

proc solve(sc: Scanner) =
  let n = sc.nextInt
  var sum = zero(Mint)
  for _ in 0 ..< n:
    let (a, b) = (sc.read(Mint), sc.read(Mint))
    sum += a / b
  echo sum

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

$\frac{1}{2} + \frac{1}{3} = \frac{5}{6}$ 。

入力

```text
2
1 2
1 3
```

出力

```text
831870295
```

### `single`

$N = 1$ 。

入力

```text
1
3 7
```

出力

```text
570425345
```

### `zero`

分子がすべて $0$ 。

入力

```text
2
0 5
0 998244352
```

出力

```text
0
```

### `integer_sum`

分母がすべて $1$ 。和は $P$ を超える。

入力

```text
3
998244352 1
5 1
7 1
```

出力

```text
11
```

### `same_denominator`

分母が等しく、和は整数になる。

入力

```text
3
1 4
2 4
5 4
```

出力

```text
2
```

### `cancel`

和が $0$ になる。 $\frac{1}{2} - \frac{1}{2}$ 。

入力

```text
2
1 2
998244352 2
```

出力

```text
0
```

### `zero_then_add`

途中の和が $0$ になった後も足し続ける。

入力

```text
3
1 3
998244352 3
2 5
```

出力

```text
199648871
```

### `max_values`

値が上限。 $\frac{-1}{-1}$ と $\frac{-1}{1}$ と $\frac{1}{-1}$ の和。

入力

```text
3
998244352 998244352
998244352 1
1 998244352
```

出力

```text
998244352
```

### `denominator_product_one`

分母の積が $1$ になる。 $2 \cdot 499122177 \equiv 1$ 。

入力

```text
3
1 2
1 499122177
1 3
```

出力

```text
831870297
```
