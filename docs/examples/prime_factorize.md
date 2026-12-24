# 多数の値の素因数分解

自作の例題（問題 ID `prime_factorize`）

使うモジュール: [素因数分解](../modules/prime-factorization/README.md)

## 問題文

$Q$ 個の正の整数 $a_1, \dots, a_Q$ を、それぞれ素因数分解する。

### 入力

```text
Q
a_1 a_2 … a_Q
```

値は、空白・タブ・改行のどれで区切られていてもよく、間に余分な空白や空行があってもよい。

### 出力

値ごとに 1 行で、素因数の個数（同じ素因数も重ねて数える）と、昇順に並べた素因数を空白区切りで出力する。

### 制約

- $1 \le Q \le 2 \times 10^5$
- $1 \le a_i \le 10^7$

## 考え方

値の上限が $10^7$ と小さく、個数が多いので、`SpfSieve` を 1 度だけ作る。最小の素因数で割ることを繰り返すので、1 個の分解は $O(\log a_i)$ で済む。

## 実装例

### Rust

[`examples/prime_factorize.rs`](../../examples/prime_factorize.rs)

```rust
use competition::SpfSieve;
use std::fmt::Write;

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|token| token.parse::<usize>().unwrap());
    let q = tokens.next().unwrap();
    let sieve = SpfSieve::new(10_000_000);

    let mut output = String::new();
    for x in tokens.take(q) {
        let factors = sieve.factorize(x);
        let count: u32 = factors.iter().map(|&(_, e)| e).sum();
        write!(output, "{count}").unwrap();
        for (p, e) in factors {
            for _ in 0..e {
                write!(output, " {p}").unwrap();
            }
        }
        output.push('\n');
    }
    output
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&input));
}
```

### Nim

[`nim/examples/prime_factorize.nim`](../../nim/examples/prime_factorize.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let q = sc.nextInt
  let sieve = initSpfSieve(10_000_000)
  for _ in 0 ..< q:
    let factors = sieve.factorize(sc.nextInt)
    stdout.write factors.iter.map((_, e) => e).sum
    for (p, e) in factors:
      for _ in 0 ..< e: stdout.write " ", p
    stdout.write "\n"

solve(initScanner(stdin.readAll))
```

## サンプル

### `basic`

1、合成数、素数、素数のべきの積。

入力

[`tests/problems/prime_factorize/basic.in`](../../tests/problems/prime_factorize/basic.in)

```text
4
1 12 97 1000000
```

出力

[`tests/problems/prime_factorize/basic.out`](../../tests/problems/prime_factorize/basic.out)

```text
0
3 2 2 3
1 97
12 2 2 2 2 2 2 5 5 5 5 5 5
```

### `all_one`

全て空の分解。

入力

[`tests/problems/prime_factorize/all_one.in`](../../tests/problems/prime_factorize/all_one.in)

```text
3
1 1 1
```

出力

[`tests/problems/prime_factorize/all_one.out`](../../tests/problems/prime_factorize/all_one.out)

```text
0
0
0
```

### `duplicate_unsorted`

重複、順不同、入力順の保持。

入力

[`tests/problems/prime_factorize/duplicate_unsorted.in`](../../tests/problems/prime_factorize/duplicate_unsorted.in)

```text
7
97 1 97 2 1000000 1 2
```

出力

[`tests/problems/prime_factorize/duplicate_unsorted.out`](../../tests/problems/prime_factorize/duplicate_unsorted.out)

```text
1 97
0
1 97
1 2
12 2 2 2 2 2 2 5 5 5 5 5 5
0
1 2
```

### `largest_prime_square`

上限内で最大の素数の 2 乗。

入力

[`tests/problems/prime_factorize/largest_prime_square.in`](../../tests/problems/prime_factorize/largest_prime_square.in)

```text
1
9840769
```

出力

[`tests/problems/prime_factorize/largest_prime_square.out`](../../tests/problems/prime_factorize/largest_prime_square.out)

```text
2 3137 3137
```

### `many_primes`

異なる素因数の数の最大（8）。

入力

[`tests/problems/prime_factorize/many_primes.in`](../../tests/problems/prime_factorize/many_primes.in)

```text
4
30030 510510 9699690 8648640
```

出力

[`tests/problems/prime_factorize/many_primes.out`](../../tests/problems/prime_factorize/many_primes.out)

```text
6 2 3 5 7 11 13
7 2 3 5 7 11 13 17
8 2 3 5 7 11 13 17 19
13 2 2 2 2 2 2 3 3 3 5 7 11 13
```

### `multiline`

値が複数行に分かれた入力。

入力

[`tests/problems/prime_factorize/multiline.in`](../../tests/problems/prime_factorize/multiline.in)

```text
3
2
3
4
```

出力

[`tests/problems/prime_factorize/multiline.out`](../../tests/problems/prime_factorize/multiline.out)

```text
1 2
1 3
2 2 2
```

### `near_upper`

上限の直下と上限。

入力

[`tests/problems/prime_factorize/near_upper.in`](../../tests/problems/prime_factorize/near_upper.in)

```text
11
9999990 9999991 9999992 9999993 9999994 9999995 9999996 9999997 9999998 9999999 10000000
```

出力

[`tests/problems/prime_factorize/near_upper.out`](../../tests/problems/prime_factorize/near_upper.out)

```text
9 2 3 3 3 5 7 11 13 37
1 9999991
4 2 2 2 1249999
2 3 3333331
3 2 43 116279
4 5 17 71 1657
5 2 2 3 191 4363
2 7 1428571
2 2 4999999
4 3 3 239 4649
14 2 2 2 2 2 2 2 5 5 5 5 5 5 5
```

### `one_to_thirty`

小さい値の網羅。

入力

[`tests/problems/prime_factorize/one_to_thirty.in`](../../tests/problems/prime_factorize/one_to_thirty.in)

```text
30
1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30
```

出力

[`tests/problems/prime_factorize/one_to_thirty.out`](../../tests/problems/prime_factorize/one_to_thirty.out)

```text
0
1 2
1 3
2 2 2
1 5
2 2 3
1 7
3 2 2 2
2 3 3
2 2 5
1 11
3 2 2 3
1 13
2 2 7
2 3 5
4 2 2 2 2
1 17
3 2 3 3
1 19
3 2 2 5
2 3 7
2 2 11
1 23
4 2 2 2 3
2 5 5
2 2 13
3 3 3 3
3 2 2 7
1 29
3 2 3 5
```

### `power_of_two`

指数の最大（23）。

入力

[`tests/problems/prime_factorize/power_of_two.in`](../../tests/problems/prime_factorize/power_of_two.in)

```text
6
2 4 8 1024 4194304 8388608
```

出力

[`tests/problems/prime_factorize/power_of_two.out`](../../tests/problems/prime_factorize/power_of_two.out)

```text
1 2
2 2 2
3 2 2 2
10 2 2 2 2 2 2 2 2 2 2
22 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2
23 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2
```

### `prime_power`

奇素数の高いべき。

入力

[`tests/problems/prime_factorize/prime_power.in`](../../tests/problems/prime_factorize/prime_power.in)

```text
5
27 4782969 9765625 5764801 1771561
```

出力

[`tests/problems/prime_factorize/prime_power.out`](../../tests/problems/prime_factorize/prime_power.out)

```text
3 3 3 3
14 3 3 3 3 3 3 3 3 3 3 3 3 3 3
10 5 5 5 5 5 5 5 5 5 5
8 7 7 7 7 7 7 7 7
6 11 11 11 11 11 11
```

### `semiprime`

大きい余因子、 $\sqrt{\text{上限}}$ 付近の 2 素数。

入力

[`tests/problems/prime_factorize/semiprime.in`](../../tests/problems/prime_factorize/semiprime.in)

```text
5
6 9998243 9999998 9999993 9922331
```

出力

[`tests/problems/prime_factorize/semiprime.out`](../../tests/problems/prime_factorize/semiprime.out)

```text
2 2 3
3 29 109 3163
2 2 4999999
2 3 3333331
2 3137 3163
```

### `single_one`

Q と a の下限。

入力

[`tests/problems/prime_factorize/single_one.in`](../../tests/problems/prime_factorize/single_one.in)

```text
1
1
```

出力

[`tests/problems/prime_factorize/single_one.out`](../../tests/problems/prime_factorize/single_one.out)

```text
0
```

### `small`

最小の素数、素数の 2 乗。

入力

[`tests/problems/prime_factorize/small.in`](../../tests/problems/prime_factorize/small.in)

```text
3
2 3 4
```

出力

[`tests/problems/prime_factorize/small.out`](../../tests/problems/prime_factorize/small.out)

```text
1 2
1 3
2 2 2
```

### `type_boundary`

`u8`・`u16` の境界。

入力

[`tests/problems/prime_factorize/type_boundary.in`](../../tests/problems/prime_factorize/type_boundary.in)

```text
6
255 256 257 65535 65536 65537
```

出力

[`tests/problems/prime_factorize/type_boundary.out`](../../tests/problems/prime_factorize/type_boundary.out)

```text
3 3 5 17
8 2 2 2 2 2 2 2 2
1 257
4 3 5 17 257
16 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2
1 65537
```

### `upper`

上限ちょうど、上限付近の素数。

入力

[`tests/problems/prime_factorize/upper.in`](../../tests/problems/prime_factorize/upper.in)

```text
2
10000000 9999991
```

出力

[`tests/problems/prime_factorize/upper.out`](../../tests/problems/prime_factorize/upper.out)

```text
14 2 2 2 2 2 2 2 5 5 5 5 5 5 5
1 9999991
```
