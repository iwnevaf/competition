# 階乗の表と二項係数（FactorialTable）

> **未実装**（実装は [#162](https://github.com/iwnevaf/competition/issues/162)）

素数 $P$ を法として、階乗・階乗の逆元・二項係数を求める。値は[素数を法とする有限体](../prime-field/README.md)の `Fp` で受け取る。

**使い分け:** 照会の個数と $n$ の大きさで選ぶ。

| 使うもの | 前処理 | 向く用途 |
|---|---|---|
| `FactorialTable` | $O(N + \log P)$ 、約 $8N$ バイト | $n \le N$ の二項係数を何度も求める。1 回につき $O(1)$ 。 $N = 10^7$ 程度まで |
| `Mint::binomial` | なし | $n$ が大きくて表を作れない。 $\min(k, n - k)$ が小さい二項係数を少しだけ求める |

法はコンパイル時に決まる素数に限る。入力で決まる法には使えない（[#163](https://github.com/iwnevaf/competition/issues/163) で検討する）。

- 内部: [正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [多数の二項係数](../../examples/binomial_queries.md) | `factorial_table`・`t.binomial` |
| [大きい n の二項係数](../../examples/binomial_single.md) | `Mint::binomial` |

```rust
use competition::Fp;

type Mint = Fp<998_244_353>;

let t = Mint::factorial_table(1_000_000);
assert_eq!(t.binomial(5, 2).value(), 10);
assert_eq!(t.binomial(2, 5).value(), 0);
assert_eq!(t.factorial(5).value(), 120);
assert_eq!(Mint::binomial(1_000_000_000, 1).value(), 1_755_647); // 10^9 mod P

// MISSISSIPPI の並べ替え: 11! / (1! 4! 4! 2!)
let mut ways = t.factorial(11);
for c in [1, 4, 4, 2] {
    ways *= t.inv_factorial(c);
}
assert_eq!(ways.value(), 34650);
```

```nim
import competition

type Mint = Fp[998244353]

let t = Mint.factorialTable(1_000_000)
doAssert t.binomial(5, 2).value == 10
doAssert t.binomial(2, 5).value == 0
doAssert t.factorial(5).value == 120
doAssert Mint.binomial(1_000_000_000, 1).value == 1755647 # 10^9 mod P

# MISSISSIPPI の並べ替え: 11! / (1! 4! 4! 2!)
var ways = t.factorial(11)
for c in [1, 4, 4, 2]: ways *= t.invFactorial(c)
doAssert ways.value == 34650
```

## 状態

$P$ は `Fp<P>`・`Fp[P]` の法で、 $2^{31}$ 未満の素数とする。`type Mint = Fp<998_244_353>;`・`type Mint = Fp[998244353]` のように付けた別名を `Mint` と書く。

`FactorialTable<P>`・`FactorialTable[P]` の値 $t$ は、上限 $N$ （ $0 \le N < P$ ）と、 $0 \le i \le N$ についての $i! \bmod P$ と $(i!)^{-1} \bmod P$ の表を表す。作った後は変わらない。

整数 $n, k \ge 0$ の二項係数を次のように書く。 $k > n$ のときは $0$ である。

$$
\binom{n}{k} = \frac{n!}{k! \cdot (n-k)!} \qquad (0 \le k \le n)
$$

以下で「失敗」は、Rust では release ビルドでもパニックし、Nim では `Defect` になることを指す。

## 表を作る

| Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|
| `Mint::factorial_table(N)` | `Mint.factorialTable(N)` | 上限 $N$ の表 | $O(N + \log P)$ |

- 照会する $n$ の最大値を $N$ とする。 $\binom{n + k}{k}$ のように足した値を使うなら、その和の最大値にする。
- $N < P$ を前提とし、 $N \ge P$ なら失敗する。 $N \ge P$ では $N! \equiv 0 \pmod P$ となり、逆元がない。Nim では負の $N$ でも失敗する。
- 作成には 1 回あたり $N$ に比例する時間がかかるので、`solve` の初めに 1 度だけ作る。

```rust
impl<const P: u32> Fp<P> {
    pub fn factorial_table(limit: usize) -> FactorialTable<P>;
}

pub struct FactorialTable<const P: u32> { /* 非公開 */ }
```

```nim
type FactorialTable*[P: static int] = object
proc factorialTable*[P: static int](t: typedesc[Fp[P]]; limit: int): FactorialTable[P]
```

## 表への照会

どれも $O(1)$ 。

| 操作 | Rust | Nim | 返す値 |
|---|---|---|---|
| 上限 | `t.limit()` | `t.limit` | $N$ |
| 階乗 | `t.factorial(n)` | `t.factorial(n)` | $n! \bmod P$ 。 $0! = 1$ |
| 階乗の逆元 | `t.inv_factorial(n)` | `t.invFactorial(n)` | $n! \cdot y \equiv 1 \pmod P$ となる $y$ |
| 二項係数 | `t.binomial(n, k)` | `t.binomial(n, k)` | $\binom{n}{k} \bmod P$ 。 $k > n$ なら $0$ |

- $n \le N$ を前提とし、 $n > N$ なら失敗する。`binomial` では、 $k > n$ で答えが $0$ になる場合も $n$ の範囲を調べる。
- $k$ に上限はない。Nim では負の $n$ や $k$ でも失敗する。
- Rust の引数は `usize` なので、`t.binomial(n, k - 1)` は $k = 0$ のとき引数の計算で桁あふれする。debug ビルドではパニックし、release ビルドでは値が回って $0$ を返す。 $k = 0$ を先に分ける。Nim では $k - 1$ が負になり失敗する。

```rust
impl<const P: u32> FactorialTable<P> {
    pub fn limit(&self) -> usize;
    pub fn factorial(&self, n: usize) -> Fp<P>;
    pub fn inv_factorial(&self, n: usize) -> Fp<P>;
    pub fn binomial(&self, n: usize, k: usize) -> Fp<P>;
}
```

```nim
proc limit*[P: static int](t: FactorialTable[P]): int
proc factorial*[P: static int](t: FactorialTable[P]; n: int): Fp[P]
proc invFactorial*[P: static int](t: FactorialTable[P]; n: int): Fp[P]
proc binomial*[P: static int](t: FactorialTable[P]; n, k: int): Fp[P]
```

## 表を作らない二項係数

| Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|
| `Mint::binomial(n, k)` | `Mint.binomial(n, k)` | $\binom{n}{k} \bmod P$ 。 $k > n$ なら $0$ | $O(\min(k, n - k) + \log P)$ 。 $k > n$ なら $O(1)$ |

- $n$ に上限はなく、 $n \ge P$ でも正しい。
- $k \le n$ のときは $\min(k, n - k) < P$ を前提とし、満たさなければ失敗する。
- Nim では負の $n$ や $k$ でも失敗する。

```rust
impl<const P: u32> Fp<P> {
    pub fn binomial(n: usize, k: usize) -> Self;
}
```

```nim
proc binomial*[P: static int](t: typedesc[Fp[P]]; n, k: int): Fp[P]
```
