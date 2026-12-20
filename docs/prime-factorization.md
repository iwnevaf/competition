# 素数の篩・素因数分解・約数列挙

素数の列挙、素数判定、素因数分解、約数の列挙を扱う。使い方で次の 3 つに分ける。

| 型・関数 | 持つもの | 向く用途 |
|---|---|---|
| `BitSieve`（`primes_up_to` も使う） | 奇数のビット列と素数の列 | 素数の列挙、大きい値の判定や分解 |
| `SpfSieve` | 奇数の最小素因数表と素数の列 | 上限以下の値を大量に分解 |
| `is_prime`・`factorize`・`divisors` | 前処理なし | 少数の値を調べる |

Miller–Rabin と Pollard の rho 法は対象外で、別の仕様 Issue で扱う。Library Checker の `factorize`（`10^18` 以下）は、この仕様の試し割りでは対象外である。

## 抽象版のインターフェース

```rust
/// limit 以下の素数を昇順で返す。
pub fn primes_up_to(limit: usize) -> Vec<usize>;

/// 奇数だけをビットで持つ篩。
pub struct BitSieve { /* 非公開 */ }
/// 奇数の最小素因数表を持つ篩。公開するメソッドは BitSieve と同じ。
pub struct SpfSieve { /* 非公開 */ }

// BitSieve と SpfSieve の両方が持つ固有メソッド
pub fn new(limit: usize) -> Self;
pub fn limit(&self) -> usize;
pub fn primes(&self) -> &[usize];
pub fn is_prime(&self, n: usize) -> bool;
pub fn smallest_prime_factor(&self, n: usize) -> Option<usize>;
pub fn factorize(&self, n: usize) -> Vec<(usize, u32)>;
pub fn divisors(&self, n: usize) -> Vec<usize>;

// 前処理なし
pub fn is_prime<T>(n: T) -> bool
where
    T: Integer + TryInto<u64> + TryFrom<u64>;
pub fn factorize<T>(n: T) -> Vec<(T, u32)>
where
    T: Integer + TryInto<u64> + TryFrom<u64>;
pub fn divisors<T>(n: T) -> Vec<T>
where
    T: Integer + TryInto<u64> + TryFrom<u64>;

/// ヘルパー。`n.is_prime()`・`n.factorize()`・`n.divisors()` は同名の自由関数を呼ぶだけ。
pub trait FactorizeExt: Integer + TryInto<u64> + TryFrom<u64> {
    fn is_prime(self) -> bool;
    fn factorize(self) -> Vec<(Self, u32)>;
    fn divisors(self) -> Vec<Self>;
}
```

`FactorizeExt` は、境界を満たすすべての型に実装する。2 つの篩は同じシグネチャにそろえるが、共通のトレイトは作らない。両方を受け取るジェネリックな呼び出しが必要になったら検討する。

## 契約

### 共通

- `is_prime` は、0 と 1 に `false` を返す。
- `factorize` は `(素数, 指数)` を素数の昇順で返す。指数は 1 以上で、`factorize(1)` は空。
- `divisors` は正の約数を昇順・重複なしで返す。`divisors(1) == [1]`。
- `factorize(0)` と `divisors(0)` は panic する。

### 篩

- `new(limit)` と `primes_up_to(limit)` の上限は、`limit` を含む。`primes()` は `limit` 以下の素数を昇順で返し、`limit` が 0・1 なら空。
- `limit` は作成時に固定し、後から広げない。大きい値が必要なら作り直す。
- `is_prime`・`smallest_prime_factor`・`factorize`・`divisors` は `n <= limit²` に対応し、`n > limit²` では panic する。この範囲の判定は、0 と 1 の扱いより先に行う（`limit == 0` の篩では 1 も範囲外で panic する）。試し割りの自由関数へ自動で切り替えない。
- `smallest_prime_factor` は、0 と 1 に `None` を返す。
- `SpfSieve::new` は `limit > u32::MAX` で panic する。
- `BitSieve` と `SpfSieve` は、対応する引数に同じ結果を返す。

### 前処理なしの関数

- `n` が負、または `u64::MAX` を超える場合は panic する。`n.is_prime()` などのメソッド形も同じ。
- `u64::MAX` 以下でも、値が大きいと試し割りは時間がかかる（`10^12` 程度までを目安にする）。

`TryInto<u64>`・`TryFrom<u64>` の境界と `u64` の範囲は、後から rho 法に差し替えても呼び出し側が変わらないように、この段階で定める。差し替えは別の仕様 Issue で扱い、戻り値・順序・panic の条件は変えない。

## 考え方と正しさ

- 合成数 `n` は `√n` 以下の素因数を持つ。`n <= limit²` なら、その素因数は `limit` 以下なので、`primes()` で順に割れば分解できる。素数 `p` が `p² > 残り` になるか、`primes()` を使い切った時点で、1 より大きい残りは素数である（残りは `limit²` 以下で、合成数なら必要な素因数が `primes()` にあるため）。
- `BitSieve` はエラトステネスの篩で、奇数 1 個を 1 ビットで表す。区間には分けていない。分けると `limit = 5×10^8` の列挙は約 2.6 秒から約 1.3 秒になったが、分けなくても制限の 10 秒に収まるため、コードの短さを優先した。
- `SpfSieve` は、合成数の最小素因数を記録し、素数は 0 で表す。`limit <= u32::MAX` では合成数の最小素因数が 65535 以下なので、`u16` に収まる。
- `SpfSieve` は、`limit` を超える値を素数で割り、残りが `limit` 以下になったら表を引く。
- `divisors` は、素因数分解の結果から約数を作り、昇順に並べる。

## 計算量

`π(x)` は `x` 以下の素数の個数、`τ` は約数の個数。

| 操作 | `BitSieve` | `SpfSieve` |
|---|---|---|
| `new(limit)` | `O(limit log log limit)` | `O(limit log log limit)` |
| 表のメモリ | 約 `limit / 16` バイト | 約 `limit` バイト |
| `primes()` のメモリ | `8 π(limit)` バイト（64 ビット環境） | 同じ |
| `is_prime`（`n <= limit`） | `O(1)` | `O(1)` |
| `smallest_prime_factor`・`factorize`（`n <= limit`） | `O(π(√n) + log n)` | `O(log n)` |
| 上の 3 操作（`n > limit`） | `O(π(√n) + log n)` | `O(π(√n) + log n)` |
| `divisors` | `factorize` の時間 + `O(τ log τ)` | `factorize` の時間 + `O(τ log τ)` |

`limit = 10^7` では、素数の列が約 5.3 MB、表は `BitSieve` が約 0.6 MB、`SpfSieve` が約 10 MB になる。

`primes_up_to` の時間は `BitSieve::new` と同じ。前処理なしの `is_prime`・`factorize` は `O(√n)`、`divisors` は `O(√n + τ log τ)`。

`SpfSieve` を分けるのは、上限以下の値を大量に分解すると、素数での試し割りの `π(√n)` が効くためである（`n` が `10^7` 付近の素数なら約 450 回の除算）。

## 提出例の比較

```rust
// 例 1: N 以下の素数を列挙する
let primes = primes_up_to(n);

// 例 2: 多数の値を分解する。型名と必要な上限を変えるだけで篩を差し替えられる
let sieve = SpfSieve::new(max);                 // 上限以下の値が多いとき
let sieve = BitSieve::new(max.isqrt() + 1);     // メモリを抑えるとき
for x in a {
    let factors = sieve.factorize(x);
}

// 例 3: 大きい値 1 つの約数を調べる
let ds = divisors(n);                           // 抽象版
let ds = n.divisors();                          // ヘルパー
```

`FactorizeExt` は打鍵数をほとんど変えない。AGENTS.md の「自由関数とメソッドの両方を公開する」に合わせて置く。

## 自作の例題

[自作の例題の手順](self-made-problems.md)に従う。答えは一意なので、出力をそのまま比べる。

### `prime_factorize`

- **問題:** `Q` 個の正の整数を、それぞれ素因数分解する。
- **入力:** `Q`、続けて `a_1 … a_Q`。
- **出力:** 値ごとに 1 行で、素因数の個数（重複を数える）と、昇順に並べた素因数。
- **制約:** `1 <= Q <= 2×10^5`、`1 <= a_i <= 10^7`。
- **提出例の `solve`:** `SpfSieve::new(10^7)` を使う。

| 名前 | 入力 | 期待出力 | 確かめる境界 |
|---|---|---|---|
| `basic` | `4`<br>`1 12 97 1000000` | `0`<br>`3 2 2 3`<br>`1 97`<br>`12 2 2 2 2 2 2 5 5 5 5 5 5` | 1、合成数、素数、素数のべきの積 |
| `small` | `3`<br>`2 3 4` | `1 2`<br>`1 3`<br>`2 2 2` | 最小の素数、素数の 2 乗 |
| `upper` | `2`<br>`10000000 9999991` | `14 2 2 2 2 2 2 2 5 5 5 5 5 5 5`<br>`1 9999991` | 上限ちょうど、上限付近の素数 |

### `prime_divisors`

- **問題:** 正の整数 `n` の約数をすべて挙げる。
- **入力:** `n`。
- **出力:** 1 行目に約数の個数、2 行目に約数を昇順で。
- **制約:** `1 <= n <= 10^12`。
- **提出例の `solve`:** `n.divisors()` を使う。

| 名前 | 入力 | 期待出力 | 確かめる境界 |
|---|---|---|---|
| `one` | `1` | `1`<br>`1` | 1 |
| `square` | `36` | `9`<br>`1 2 3 4 6 9 12 18 36` | 平方数の約数が重複しない |
| `large_prime` | `999999999989` | `2`<br>`1 999999999989` | 上限付近の素数 |
| `large_square` | `999966000289` | `3`<br>`1 999983 999966000289` | 大きい素数の 2 乗 |

## 検証条件

### Library Checker

[Enumerate Primes](https://judge.yosupo.jp/problem/enumerate_primes)（問題 ID `enumerate_primes`）を `primes_up_to` で検証する。`N <= 5×10^8` の公式ケースを 1 ケース 10 秒以内で通す。

### 固定ケース

- 上限 0・1・2・3、上限が素数・素数の 2 乗の前後。
- 0・1・2、素数、素数のべき、異なる素数の積、約数の多い値（`735134400` は約数 1344 個）。
- 篩の `n = limit`・`limit + 1`・`limit²` と、`limit² + 1` で panic（`limit` が 0・1・2 の場合を含む）。panic は両方の篩の `is_prime`・`smallest_prime_factor`・`factorize`・`divisors` すべてで確かめる。
- `limit == 0` の篩に 1 を渡すと panic。
- `factorize(0)`・`divisors(0)` の panic（篩と自由関数の両方）。
- 自由関数の負の値の panic、`u64::MAX` を超える `u128` の panic。
- `u8` の 255、`i8` の 127、`u64::MAX`（`3 × 5 × 17 × 257 × 641 × 65537 × 6700417`）で途中の計算があふれないこと。
- `SpfSieve::new` の `limit > u32::MAX` の panic（64 ビット環境）。

### 愚直解との比較

- 上限 0〜200 の両方の篩で、`limit²` 以下の全ての値を、定義どおりの割り切り判定と比べる。
- 上限 0〜200 の各値で、両方の篩の `limit()`・`primes()` と `primes_up_to` を愚直解と比べる。篩を区間に分ける場合は、区間の境界をまたぐ上限でも比べる。
- `10^5` 以下の全ての値で、上限 317 と `10^5` の 2 つの篩（`n <= limit` と `n > limit` の両方を通る）と自由関数の結果が一致し、素因数の積が元の値になる。
- 乱択で、大きい上限の篩の `limit` 前後と `limit²` 以下の値を、自由関数と比べる。シードを固定し、失敗した入力を出力する。
- メソッド形が自由関数と同じ結果を返す。

### 大きな入力

release ビルドで次を確かめる。debug ビルドの上限は実装 PR で緩めに定め、実行環境とともに記録する。

- 両方の篩で、`limit = 10^7` の構築と、`10^7` 以下の `2×10^5` 個の分解を 5 秒以内（素数の個数は 664579）。
- 両方の篩で、`limit = 10^6` を使い、`10^12` 以下の 100 個（`999999999989` を含む）の分解を 5 秒以内。
- 自由関数で、`999999999989` の判定・分解・約数列挙を 5 秒以内。

## 実装と計測結果

実装は [`src/prime_sieve.rs`](../src/prime_sieve.rs) と [`src/trial_division.rs`](../src/trial_division.rs)。提出形の例は [enumerate_primes](../examples/library_checker_enumerate_primes.rs)・[prime_factorize](../examples/prime_factorize.rs)・[prime_divisors](../examples/prime_divisors.rs) にある。

契約は [`tests/prime_sieve.rs`](../tests/prime_sieve.rs)、自作の例題は [`tests/problems/prime.rs`](../tests/problems/prime.rs) で検証する。大きな入力の時間上限は、release ビルドで 5 秒、debug ビルドでは契約テストが 30 秒、自作の例題（提出形は常に `-O` でビルドする）が 10 秒。

2026-12-20 に Linux（22 スレッド）、rustc 1.99.1 で測った値は次のとおり。

- `enumerate_primes`（`rustc --edition=2024 -O`）: 公式 10 ケースがすべて成功し、最長は約 1.8 秒。
- `prime_factorize` の上限の入力（`10^7` 付近の `2×10^5` 個）: 約 0.1 秒。
- `tests/prime_sieve.rs` の 17 テスト全体（release）: 約 0.24 秒。
