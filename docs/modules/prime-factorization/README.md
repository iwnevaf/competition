# 素数の篩・素因数分解・約数の列挙

素数の列挙、素数判定、素因数分解、約数の列挙をする。

**使い分け:** 調べる値の個数と大きさで選ぶ。

| 使うもの | 前処理 | 向く用途 |
|---|---|---|
| `is_prime`・`factorize`・`divisors`（自由関数・メソッド） | なし | 少数の値を調べる。1 個につき $O(\sqrt n)$ で、 $n \le 10^{12}$ 程度まで |
| `primes_up_to` | — | $N$ 以下の素数の一覧だけが欲しい |
| `SpfSieve` | $O(N \log \log N)$ 、約 $N$ バイト | $N$ 以下の多数の値を分解する。1 個につき $O(\log n)$ |
| `BitSieve` | $O(N \log \log N)$ 、約 $N / 16$ バイト | $N$ 以下の多数の値の素数判定。 $N^2$ 以下の値の分解をメモリを抑えて行う |

$10^{18}$ 程度の値の分解（ポラードのロー法など）は、まだない。

- ソース: [Rust（`prime_sieve`）](../../../src/prime_sieve.rs) · [Rust（`trial_division`）](../../../src/trial_division.rs) · [Nim（`prime_sieve`）](../../../nim/src/competition/prime_sieve.nim) · [Nim（`trial_division`）](../../../nim/src/competition/trial_division.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [素数の列挙](../../examples/library_checker_enumerate_primes.md) | `primes_up_to` |
| [多数の値の素因数分解](../../examples/prime_factorize.md) | `SpfSieve`・`factorize` |
| [約数の列挙](../../examples/prime_divisors.md) | `n.divisors()` |

```rust
use competition::{SpfSieve, divisors, factorize, is_prime, primes_up_to};

assert!(is_prime(97_u64));
assert_eq!(factorize(360_u64), [(2, 3), (3, 2), (5, 1)]); // 2^3 · 3^2 · 5
assert_eq!(divisors(12_u64), [1, 2, 3, 4, 6, 12]);
assert_eq!(primes_up_to(10), [2, 3, 5, 7]);

let sieve = SpfSieve::new(1000);
assert_eq!(sieve.factorize(360), [(2, 3), (3, 2), (5, 1)]);
```

```nim
import competition

doAssert 97.isPrime
doAssert 360.factorize == @[(2, 3), (3, 2), (5, 1)] # 2^3 · 3^2 · 5
doAssert 12.divisors == @[1, 2, 3, 4, 6, 12]
doAssert primesUpTo(10) == @[2, 3, 5, 7]

let sieve = initSpfSieve(1000)
doAssert sieve.factorize(360) == @[(2, 3), (3, 2), (5, 1)]
```

## 入力

調べる整数を $n$ 、篩の上限を $N$ とする。 $n \ge 1$ の素因数分解を次のように書く。

$$
n = p_1^{e_1} p_2^{e_2} \cdots p_k^{e_k}, \qquad p_1 < p_2 < \dots < p_k \text{ は素数}, \quad e_i \ge 1
$$

$x$ 以下の素数の個数を $\pi(x)$ 、 $n$ の正の約数の個数を $\tau$ と書く。

どの方法でも、次の 3 つの操作は同じ値を返す。

| 操作 | 返す値 | $n$ の下限 |
|---|---|---|
| `is_prime`・`isPrime` | $n$ が素数か。 $0$ と $1$ は `false` | $n \ge 0$ |
| `factorize` | 組 $(p_i, e_i)$ を $p_i$ の昇順に並べた列。 $n = 1$ なら空 | $n \ge 1$ |
| `divisors` | $n$ の正の約数を、昇順に重複なく並べた列。 $n = 1$ なら $(1)$ | $n \ge 1$ |

下限を満たさない $n$ や、篩の範囲を超える $n$ を渡すと、Rust ではパニックし、Nim では `Defect` になる。

## 前処理なしの関数

| Rust | Nim | 計算量 |
|---|---|---|
| `is_prime(n)`・`n.is_prime()` | `n.isPrime` | $O(\sqrt n)$ |
| `factorize(n)`・`n.factorize()` | `n.factorize` | $O(\sqrt n)$ |
| `divisors(n)`・`n.divisors()` | `n.divisors` | $O(\sqrt n + \tau \log \tau)$ |

- `n` は組み込みの整数型なら何でもよく、同じ型で結果を返す。Rust の 128 ビット整数では、`u64::MAX` を超えるとパニックする。
- Rust でメソッドとして呼ぶには `use competition::FactorizeExt;` が要る。型を付けない整数リテラルは `i32` とみなされるので、大きい値は `1_000_000_007_u64.divisors()` のように型を付ける。

```rust
pub fn is_prime<T>(n: T) -> bool
where
    T: Integer + TryInto<u64> + TryFrom<u64>;
pub fn factorize<T>(n: T) -> Vec<(T, u32)>
where
    T: Integer + TryInto<u64> + TryFrom<u64>;
pub fn divisors<T>(n: T) -> Vec<T>
where
    T: Integer + TryInto<u64> + TryFrom<u64>;
```

```nim
proc isPrime*[T: SomeInteger](n: T): bool
proc factorize*[T: SomeInteger](n: T): seq[(T, int)]
proc divisors*[T: SomeInteger](n: T): seq[T]
```

## 素数の列挙

| Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|
| `primes_up_to(N)` | `primesUpTo(N)` | $N$ 以下の素数を昇順に並べた列。 $N < 2$ なら空 | $O(N \log \log N)$ |

Nim で $N$ が負なら `Defect` になる。

```rust
pub fn primes_up_to(limit: usize) -> Vec<usize>;
```

```nim
proc primesUpTo*(limit: int): seq[int]
```

## 篩

`BitSieve` と `SpfSieve` は、同じ操作を持ち、同じ値を返す。上限 $N$ を決めて 1 度だけ作り、何度も使う。

| 操作 | Rust | Nim | 返す値 |
|---|---|---|---|
| 作る | `SpfSieve::new(N)`・`BitSieve::new(N)` | `initSpfSieve(N)`・`initBitSieve(N)` | 上限 $N$ の篩 |
| 上限 | `s.limit()` | `s.limit` | $N$ |
| 素数の列 | `s.primes()` | `s.primes` | $N$ 以下の素数を昇順に並べた列 |
| 素数判定 | `s.is_prime(n)` | `s.isPrime(n)` | $n$ が素数か |
| 最小の素因数 | `s.smallest_prime_factor(n)` | `s.smallestPrimeFactor(n)` | $p_1$ を `Some`・`some` で返す。 $n \le 1$ なら `None`・`none` |
| 素因数分解 | `s.factorize(n)` | `s.factorize(n)` | 組 $(p_i, e_i)$ の列 |
| 約数 | `s.divisors(n)` | `s.divisors(n)` | 約数の列 |

- **範囲:** どの照会も $n \le N^2$ まで使える。 $N = \lceil \sqrt{\max n} \rceil$ として作れば足りるが、 $n > N$ の照会は遅くなる。
- 照会の範囲は、 $n$ が $0$ や $1$ のときも調べる。 $n > N^2$ なら、Rust ではパニックし、Nim では `Defect` になる。Nim では負の $n$ も `Defect` になる。
- `SpfSieve` の上限は $N < 2^{32}$ とする。 $N \ge 2^{32}$ なら、Rust ではパニックし、Nim では `Defect` になる。Nim では、どちらの篩も負の $N$ で `Defect` になる。
- 篩は $N = 10^7$ で、素数の列が約 5.3 MB、表が `BitSieve` で約 0.6 MB、`SpfSieve` で約 10 MB になる。

| 照会の計算量 | `BitSieve` | `SpfSieve` |
|---|---|---|
| `is_prime`（ $n \le N$ ） | $O(1)$ | $O(1)$ |
| `smallest_prime_factor`（ $n \le N$ ） | $O(\pi(\sqrt n))$ | $O(1)$ |
| `factorize`（ $n \le N$ ） | $O(\pi(\sqrt n) + \log n)$ | $O(\log n)$ |
| `is_prime`・`smallest_prime_factor`（ $n > N$ ） | $O(\pi(\sqrt n))$ | $O(\pi(\sqrt n))$ |
| `factorize`（ $n > N$ ） | $O(\pi(\sqrt n) + \log n)$ | $O(\pi(\sqrt n) + \log n)$ |
| `divisors` | `factorize` $+ O(\tau \log \tau)$ | `factorize` $+ O(\tau \log \tau)$ |

```rust
pub struct BitSieve { /* 非公開 */ }
pub struct SpfSieve { /* 非公開 */ }

// どちらの篩も同じ
pub fn new(limit: usize) -> Self;
pub fn limit(&self) -> usize;
pub fn primes(&self) -> &[usize];
pub fn is_prime(&self, n: usize) -> bool;
pub fn smallest_prime_factor(&self, n: usize) -> Option<usize>;
pub fn factorize(&self, n: usize) -> Vec<(usize, u32)>;
pub fn divisors(&self, n: usize) -> Vec<usize>;
```

```nim
type BitSieve* = object
type SpfSieve* = object
proc initBitSieve*(limit: int): BitSieve
proc initSpfSieve*(limit: int): SpfSieve
proc limit*(s: BitSieve | SpfSieve): int
proc primes*(s: BitSieve | SpfSieve): lent seq[int]
proc isPrime*(s: BitSieve; n: int): bool
proc isPrime*(s: SpfSieve; n: int): bool
proc smallestPrimeFactor*(s: BitSieve | SpfSieve; n: int): Option[int]
proc factorize*(s: BitSieve; n: int): seq[(int, int)]
proc factorize*(s: SpfSieve; n: int): seq[(int, int)]
proc divisors*(s: BitSieve | SpfSieve; n: int): seq[int]
```
