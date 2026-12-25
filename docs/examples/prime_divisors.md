# 約数の列挙

自作の例題（問題 ID `prime_divisors`）

使うモジュール: [素因数分解](../modules/prime-factorization/README.md)、[Scanner](../modules/scanner/README.md)

## 問題文

正の整数 $n$ の約数をすべて求める。

### 入力

```text
n
```

### 出力

1 行目に約数の個数、2 行目に約数を昇順に空白区切りで出力する。

### 制約

- $1 \le n \le 10^{12}$

## 考え方

調べる値は 1 個だけなので、前処理のない `divisors` を使う。 $\sqrt n \le 10^6$ までの試し割りで足りる。

## 実装例

### Rust

[`examples/prime_divisors.rs`](../../examples/prime_divisors.rs)

```rust
use competition::{FactorizeExt, Scanner};

fn solve(sc: &mut Scanner) -> String {
    let divisors = sc.u64().divisors();
    let list: Vec<String> = divisors.iter().map(u64::to_string).collect();
    format!("{}\n{}\n", divisors.len(), list.join(" "))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&mut Scanner::new(input)));
}
```

### Nim

[`nim/examples/prime_divisors.nim`](../../nim/examples/prime_divisors.nim)

```nim
import competition
import std/strutils

proc solve(sc: Scanner) =
  let divs = sc.nextInt.divisors
  echo divs.len
  echo divs.join(" ")

solve(initScanner(stdin.readAll))
```

## サンプル

### `all_nines`

上限より $1$ 小さい値。

入力

[`tests/problems/prime_divisors/all_nines.in`](../../tests/problems/prime_divisors/all_nines.in)

```text
999999999999
```

出力

[`tests/problems/prime_divisors/all_nines.out`](../../tests/problems/prime_divisors/all_nines.out)

```text
256
1 3 7 9 11 13 21 27 33 37 39 63 77 91 99 101 111 117 143 189 231 259 273 297 303 333 351 407 429 481 693 707 777 819 909 999 1001 1111 1221 1287 1313 1443 2079 2121 2331 2457 2727 2849 3003 3333 3367 3663 3737 3861 3939 4329 5291 6363 6993 7777 8547 9009 9191 9901 9999 10101 10989 11211 11817 12987 14443 15873 19089 23331 25641 26159 27027 27573 29703 29997 30303 33633 35451 37037 41107 43329 47619 48581 69307 69993 76923 78477 82719 89109 90909 100899 101101 108911 111111 123321 128713 129987 142857 145743 207921 209979 235431 248157 267327 287749 303303 326733 333333 340067 366337 369963 386139 389961 437229 534391 623763 706293 762377 863247 900991 909909 980199 999999 1000001 1020201 1099011 1109889 1158417 1311687 1415843 1603173 1871289 2287131 2564359 2589741 2702973 2729727 2940597 3000003 3060603 3297033 3475251 3740737 4029707 4247529 4762381 4809519 6861393 7000007 7693077 7769223 8108919 9000009 9181809 9891099 9910901 11000011 11222211 12089121 12742587 13000013 14287143 14428557 20584179 21000021 23079231 24326757 27000027 28207949 29732703 33000033 33336667 33666633 36267363 37000037 38227761 39000039 42861429 52386191 63000063 69237693 77000077 84623847 89198109 91000091 99000099 100010001 100999899 108802089 111000111 117000117 128584287 143000143 157158573 189000189 231000231 253871541 259000259 267594327 273000273 297000297 300030003 333000333 351000351 366703337 407000407 429000429 471475719 481000481 693000693 761614623 777000777 819000819 900090009 999000999 1001001001 1100110011 1221001221 1287001287 1414427157 1443001443 2079002079 2331002331 2457002457 2849002849 3003003003 3300330033 3367003367 3663003663 3861003861 4329004329 5291005291 6993006993 8547008547 9009009009 9900990099 10101010101 10989010989 12987012987 15873015873 25641025641 27027027027 30303030303 37037037037 47619047619 76923076923 90909090909 111111111111 142857142857 333333333333 999999999999
```

### `below_upper_composite`

上限付近の合成数（上限以下で最大の素数 999999999989 の次）。

入力

[`tests/problems/prime_divisors/below_upper_composite.in`](../../tests/problems/prime_divisors/below_upper_composite.in)

```text
999999999990
```

出力

[`tests/problems/prime_divisors/below_upper_composite.out`](../../tests/problems/prime_divisors/below_upper_composite.out)

```text
48
1 2 3 5 6 9 10 15 18 30 45 90 21649 43298 64947 108245 129894 194841 216490 324735 389682 513239 649470 974205 1026478 1539717 1948410 2566195 3079434 4619151 5132390 7698585 9238302 15397170 23095755 46191510 11111111111 22222222222 33333333333 55555555555 66666666666 99999999999 111111111110 166666666665 199999999998 333333333330 499999999995 999999999990
```

### `composite`

指数が混在。

入力

[`tests/problems/prime_divisors/composite.in`](../../tests/problems/prime_divisors/composite.in)

```text
12
```

出力

[`tests/problems/prime_divisors/composite.out`](../../tests/problems/prime_divisors/composite.out)

```text
6
1 2 3 4 6 12
```

### `four`

最小の平方数。

入力

[`tests/problems/prime_divisors/four.in`](../../tests/problems/prime_divisors/four.in)

```text
4
```

出力

[`tests/problems/prime_divisors/four.out`](../../tests/problems/prime_divisors/four.out)

```text
3
1 2 4
```

### `large_prime`

上限付近の素数。

入力

[`tests/problems/prime_divisors/large_prime.in`](../../tests/problems/prime_divisors/large_prime.in)

```text
999999999989
```

出力

[`tests/problems/prime_divisors/large_prime.out`](../../tests/problems/prime_divisors/large_prime.out)

```text
2
1 999999999989
```

### `large_square`

大きい素数の 2 乗。

入力

[`tests/problems/prime_divisors/large_square.in`](../../tests/problems/prime_divisors/large_square.in)

```text
999966000289
```

出力

[`tests/problems/prime_divisors/large_square.out`](../../tests/problems/prime_divisors/large_square.out)

```text
3
1 999983 999966000289
```

### `largest_power_of_three`

3 の最大のべき。

入力

[`tests/problems/prime_divisors/largest_power_of_three.in`](../../tests/problems/prime_divisors/largest_power_of_three.in)

```text
847288609443
```

出力

[`tests/problems/prime_divisors/largest_power_of_three.out`](../../tests/problems/prime_divisors/largest_power_of_three.out)

```text
26
1 3 9 27 81 243 729 2187 6561 19683 59049 177147 531441 1594323 4782969 14348907 43046721 129140163 387420489 1162261467 3486784401 10460353203 31381059609 94143178827 282429536481 847288609443
```

### `largest_power_of_two`

指数の最大（39）。

入力

[`tests/problems/prime_divisors/largest_power_of_two.in`](../../tests/problems/prime_divisors/largest_power_of_two.in)

```text
549755813888
```

出力

[`tests/problems/prime_divisors/largest_power_of_two.out`](../../tests/problems/prime_divisors/largest_power_of_two.out)

```text
40
1 2 4 8 16 32 64 128 256 512 1024 2048 4096 8192 16384 32768 65536 131072 262144 524288 1048576 2097152 4194304 8388608 16777216 33554432 67108864 134217728 268435456 536870912 1073741824 2147483648 4294967296 8589934592 17179869184 34359738368 68719476736 137438953472 274877906944 549755813888
```

### `million`

平方数。

入力

[`tests/problems/prime_divisors/million.in`](../../tests/problems/prime_divisors/million.in)

```text
1000000
```

出力

[`tests/problems/prime_divisors/million.out`](../../tests/problems/prime_divisors/million.out)

```text
49
1 2 4 5 8 10 16 20 25 32 40 50 64 80 100 125 160 200 250 320 400 500 625 800 1000 1250 1600 2000 2500 3125 4000 5000 6250 8000 10000 12500 15625 20000 25000 31250 40000 50000 62500 100000 125000 200000 250000 500000 1000000
```

### `one`

1。

入力

[`tests/problems/prime_divisors/one.in`](../../tests/problems/prime_divisors/one.in)

```text
1
```

出力

[`tests/problems/prime_divisors/one.out`](../../tests/problems/prime_divisors/one.out)

```text
1
1
```

### `over_u32`

32 ビット超え。

入力

[`tests/problems/prime_divisors/over_u32.in`](../../tests/problems/prime_divisors/over_u32.in)

```text
4294967296
```

出力

[`tests/problems/prime_divisors/over_u32.out`](../../tests/problems/prime_divisors/over_u32.out)

```text
33
1 2 4 8 16 32 64 128 256 512 1024 2048 4096 8192 16384 32768 65536 131072 262144 524288 1048576 2097152 4194304 8388608 16777216 33554432 67108864 134217728 268435456 536870912 1073741824 2147483648 4294967296
```

### `power_of_two`

単一の素因数。

入力

[`tests/problems/prime_divisors/power_of_two.in`](../../tests/problems/prime_divisors/power_of_two.in)

```text
1024
```

出力

[`tests/problems/prime_divisors/power_of_two.out`](../../tests/problems/prime_divisors/power_of_two.out)

```text
11
1 2 4 8 16 32 64 128 256 512 1024
```

### `prime_cube`

素数の 3 乗。

入力

[`tests/problems/prime_divisors/prime_cube.in`](../../tests/problems/prime_divisors/prime_cube.in)

```text
8
```

出力

[`tests/problems/prime_divisors/prime_cube.out`](../../tests/problems/prime_divisors/prime_cube.out)

```text
4
1 2 4 8
```

### `prime_square`

奇素数の 2 乗。

入力

[`tests/problems/prime_divisors/prime_square.in`](../../tests/problems/prime_divisors/prime_square.in)

```text
49
```

出力

[`tests/problems/prime_divisors/prime_square.out`](../../tests/problems/prime_divisors/prime_square.out)

```text
3
1 7 49
```

### `semiprime`

異なる素数の積。

入力

[`tests/problems/prime_divisors/semiprime.in`](../../tests/problems/prime_divisors/semiprime.in)

```text
6
```

出力

[`tests/problems/prime_divisors/semiprime.out`](../../tests/problems/prime_divisors/semiprime.out)

```text
4
1 2 3 6
```

### `sixteen`

素数の 4 乗。

入力

[`tests/problems/prime_divisors/sixteen.in`](../../tests/problems/prime_divisors/sixteen.in)

```text
16
```

出力

[`tests/problems/prime_divisors/sixteen.out`](../../tests/problems/prime_divisors/sixteen.out)

```text
5
1 2 4 8 16
```

### `small_prime`

素数。

入力

[`tests/problems/prime_divisors/small_prime.in`](../../tests/problems/prime_divisors/small_prime.in)

```text
97
```

出力

[`tests/problems/prime_divisors/small_prime.out`](../../tests/problems/prime_divisors/small_prime.out)

```text
2
1 97
```

### `small_times_large`

大きい余因子。

入力

[`tests/problems/prime_divisors/small_times_large.in`](../../tests/problems/prime_divisors/small_times_large.in)

```text
999999999958
```

出力

[`tests/problems/prime_divisors/small_times_large.out`](../../tests/problems/prime_divisors/small_times_large.out)

```text
4
1 2 499999999979 999999999958
```

### `square`

平方数の約数が重複しない。

入力

[`tests/problems/prime_divisors/square.in`](../../tests/problems/prime_divisors/square.in)

```text
36
```

出力

[`tests/problems/prime_divisors/square.out`](../../tests/problems/prime_divisors/square.out)

```text
9
1 2 3 4 6 9 12 18 36
```

### `three`

最小の奇素数。

入力

[`tests/problems/prime_divisors/three.in`](../../tests/problems/prime_divisors/three.in)

```text
3
```

出力

[`tests/problems/prime_divisors/three.out`](../../tests/problems/prime_divisors/three.out)

```text
2
1 3
```

### `two`

最小の素数。

入力

[`tests/problems/prime_divisors/two.in`](../../tests/problems/prime_divisors/two.in)

```text
2
```

出力

[`tests/problems/prime_divisors/two.out`](../../tests/problems/prime_divisors/two.out)

```text
2
1 2
```

### `two_large_primes`

$\sqrt{\text{上限}}$ 付近の 2 素数。

入力

[`tests/problems/prime_divisors/two_large_primes.in`](../../tests/problems/prime_divisors/two_large_primes.in)

```text
999962000357
```

出力

[`tests/problems/prime_divisors/two_large_primes.out`](../../tests/problems/prime_divisors/two_large_primes.out)

```text
4
1 999979 999983 999962000357
```

### `u32_max`

`u32` の上端。

入力

[`tests/problems/prime_divisors/u32_max.in`](../../tests/problems/prime_divisors/u32_max.in)

```text
4294967295
```

出力

[`tests/problems/prime_divisors/u32_max.out`](../../tests/problems/prime_divisors/u32_max.out)

```text
32
1 3 5 15 17 51 85 255 257 771 1285 3855 4369 13107 21845 65535 65537 196611 327685 983055 1114129 3342387 5570645 16711935 16843009 50529027 84215045 252645135 286331153 858993459 1431655765 4294967295
```

### `upper`

制約の上限。

入力

[`tests/problems/prime_divisors/upper.in`](../../tests/problems/prime_divisors/upper.in)

```text
1000000000000
```

出力

[`tests/problems/prime_divisors/upper.out`](../../tests/problems/prime_divisors/upper.out)

```text
169
1 2 4 5 8 10 16 20 25 32 40 50 64 80 100 125 128 160 200 250 256 320 400 500 512 625 640 800 1000 1024 1250 1280 1600 2000 2048 2500 2560 3125 3200 4000 4096 5000 5120 6250 6400 8000 10000 10240 12500 12800 15625 16000 20000 20480 25000 25600 31250 32000 40000 50000 51200 62500 64000 78125 80000 100000 102400 125000 128000 156250 160000 200000 250000 256000 312500 320000 390625 400000 500000 512000 625000 640000 781250 800000 1000000 1250000 1280000 1562500 1600000 1953125 2000000 2500000 2560000 3125000 3200000 3906250 4000000 5000000 6250000 6400000 7812500 8000000 9765625 10000000 12500000 12800000 15625000 16000000 19531250 20000000 25000000 31250000 32000000 39062500 40000000 48828125 50000000 62500000 64000000 78125000 80000000 97656250 100000000 125000000 156250000 160000000 195312500 200000000 244140625 250000000 312500000 320000000 390625000 400000000 488281250 500000000 625000000 781250000 800000000 976562500 1000000000 1250000000 1562500000 1600000000 1953125000 2000000000 2500000000 3125000000 3906250000 4000000000 5000000000 6250000000 7812500000 8000000000 10000000000 12500000000 15625000000 20000000000 25000000000 31250000000 40000000000 50000000000 62500000000 100000000000 125000000000 200000000000 250000000000 500000000000 1000000000000
```
