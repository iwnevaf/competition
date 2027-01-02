# 連分数の値（剰余）

> **未実装**

自作の例題（問題 ID `lazy_fp_continued_fraction`）

使うモジュール: [遅延評価する有限体](../modules/lazy-prime-field/README.md)、[素数を法とする有限体](../modules/prime-field/README.md)、[Scanner](../modules/scanner/README.md)

## 問題文

数列 $a_1, \dots, a_N$ と $b_1, \dots, b_{N-1}$ から、 $x_N = a_N$ と

$$
x_i = a_i + \frac{b_i}{x_{i+1}} \qquad (1 \le i < N)
$$

で定まる $x_1$ を、 $P = 998244353$ で割った余りで求める。

### 入力

```text
N
a_1 ... a_N
b_1 ... b_{N-1}
```

$N = 1$ のとき、3 行目はない。

### 出力

答えを $0$ 以上 $P$ 未満の整数で 1 行に出力する。

### 制約

- $1 \le N \le 5 \times 10^5$
- $0 \le a_i, b_i < P$
- $2 \le i \le N$ のすべての $i$ で、 $x_i$ は $P$ を法として $0$ でない。

## 考え方

前の結果で割るので、割る値を先にそろえて逆元をまとめて計算することはできない。 $x_{i+1} = \frac{p}{q}$ と分数のまま持てば、 $x_i = \frac{a_i p + b_i q}{p}$ となり、逆元は最後の 1 回で済む。`LazyFp` を使うと、この分子と分母の更新を書かずに、漸化式のとおりに書ける。計算量は $O(N + \log P)$ 。

数列は `Fp` で持つ。`LazyFp` で持つより、メモリが半分になり、分母の計算も減る。

## 実装例

### Rust

```rust
use competition::{Fp, LazyFp, Scanner};

const P: u32 = 998_244_353;

fn solve(sc: &mut Scanner) -> LazyFp<P> {
    let n = sc.usize();
    let a: Vec<Fp<P>> = sc.vec(n, |sc| sc.read());
    let b: Vec<Fp<P>> = sc.vec(n - 1, |sc| sc.read());
    let last = LazyFp::from(a[n - 1]);
    (0..n - 1).rev().fold(last, |x, i| a[i] + b[i] / x)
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
  let n = sc.nextInt
  let a = sc.readSeq(n, s => s.read(Mint))
  let b = sc.readSeq(n - 1, s => s.read(Mint))
  var x = a[n - 1].toLazyFp
  for i in countdown(n - 2, 0):
    x = a[i] + b[i] / x
  echo x

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

$1 + \frac{1}{2 + \frac{1}{3}} = \frac{10}{7}$ 。

入力

```text
3
1 2 3
1 1
```

出力

```text
570425346
```

### `single`

$N = 1$ 。 $b$ の行はない。

入力

```text
1
5
```

出力

```text
5
```

### `zero_single`

$N = 1$ で、答えが $0$ 。

入力

```text
1
0
```

出力

```text
0
```

### `two`

$N = 2$ 。

入力

```text
2
4 6
3
```

出力

```text
499122181
```

### `zero_b`

途中の $b_i$ が $0$ 。その先は答えに影響しない。

入力

```text
4
1 2 3 4
5 0 6
```

出力

```text
499122180
```

### `zero_a`

途中の $a_i$ が $0$ 。

入力

```text
4
0 0 0 7
2 3 5
```

出力

```text
190141782
```

### `answer_zero`

答えが $0$ 。最初の値だけは $0$ になってもよい。

入力

```text
2
998244352 2
2
```

出力

```text
0
```

### `fibonacci`

すべて $1$ 。答えは $\frac{89}{55}$ 。

入力

```text
10
1 1 1 1 1 1 1 1 1 1
1 1 1 1 1 1 1 1 1
```

出力

```text
853045176
```

### `max_values`

値が上限と、その隣。

入力

```text
3
998244352 998244352 998244352
998244352 998244351
```

出力

```text
998244351
```
