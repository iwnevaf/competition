# 素数の篩・素因数分解・約数の列挙の内部

[篩と `factorize` など](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

`FactorizeExt` は、自由関数をメソッドとしても呼べるようにする。境界を満たすすべての型に実装する。

```rust
pub trait FactorizeExt: Integer + TryInto<u64> + TryFrom<u64> {
    fn is_prime(self) -> bool;
    fn factorize(self) -> Vec<(Self, u32)>;
    fn divisors(self) -> Vec<Self>;
}
```

2 つの篩は同じシグネチャにそろえるが、共通のトレイトは作らない。両方を受け取るジェネリックな呼び出しが必要になったら検討する。

## Nim での対応

指数は `int` で返す。篩の `limit` と `n` が負の場合も `Defect` になる。

## 正しさと計算量

- 合成数 `n` は `√n` 以下の素因数を持つ。`n <= limit²` なら、その素因数は `limit` 以下なので、`primes()` で順に割れば分解できる。素数 `p` が `p² > 残り` になるか、`primes()` を使い切った時点で、1 より大きい残りは素数である（残りは `limit²` 以下で、合成数なら必要な素因数が `primes()` にあるため）。
- `BitSieve` はエラトステネスの篩で、奇数 1 個を 1 ビットで表す。区間には分けていない。分けると `limit = 5×10^8` の列挙は約 2.6 秒から約 1.3 秒になったが、分けなくても制限の 10 秒に収まるため、コードの短さを優先した。
- `SpfSieve` は、合成数の最小素因数を記録し、素数は 0 で表す。`limit <= u32::MAX` では合成数の最小素因数が 65535 以下なので、`u16` に収まる。
- `SpfSieve` は、`limit` を超える値を素数で割り、残りが `limit` 以下になったら表を引く。
- `divisors` は、素因数分解の結果から約数を作り、昇順に並べる。

篩の構築は $O(N \log \log N)$ 、素数の列のメモリは 64 ビット環境で $8 \pi(N)$ バイト。

## 設計の判断

- **篩を 2 つに分ける:** 上限以下の値を大量に分解すると、素数での試し割りの $\pi(\sqrt n)$ が効く（ $n$ が $10^7$ 付近の素数なら約 450 回の除算）ので、表を引く `SpfSieve` を分けた。
- **上限を超えたら失敗させる:** 篩の範囲を超える値で、試し割りの自由関数へ自動で切り替えない。範囲の判定は、 $0$ と $1$ の扱いより先に行う（ $N = 0$ の篩では $1$ も範囲外）。上限は作成時に固定し、後から広げない。
- **境界 `TryInto<u64>`・`TryFrom<u64>`:** 後から Miller–Rabin や Pollard のロー法に差し替えても呼び出し側が変わらないように定めた。差し替えは別の仕様 Issue で扱い、戻り値・順序・失敗の条件は変えない。
- **`FactorizeExt`:** 打鍵数はほとんど変わらないが、「自由関数とメソッドの両方を公開する」方針に合わせて置く。

型名と上限を変えるだけで、篩を差し替えられる。

```rust
let sieve = SpfSieve::new(max);             // 上限以下の値が多いとき
let sieve = BitSieve::new(max.isqrt() + 1); // メモリを抑えるとき
for x in a {
    let factors = sieve.factorize(x);
}
```

## 検証条件

以下は Rust 版について書く。Nim 版でも、符号なし整数の範囲に関わるものを除いて同じ条件を確かめる。

[素数の列挙](../../examples/library_checker_enumerate_primes.md)は、 $N \le 5 \times 10^8$ の公式ケースを 1 ケース 10 秒以内で通す。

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

約数が 1000 個を超える入力は、サンプルを置かず、上限のテストで個数・昇順・割り切れることを確かめる。

## 検証の方法と結果

```bash
# Rust
cargo test --release --test prime_sieve
cargo test --release --test problems prime::
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact enumerate_primes

# Nim
nim r --hints:off nim/tests/run.nim test_prime_sieve test_trial_division
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim enumerate_primes
```

契約は [`tests/prime_sieve.rs`](../../../tests/prime_sieve.rs)、自作の例題は [`tests/problems/prime.rs`](../../../tests/problems/prime.rs) で検証する。大きな入力の時間上限は、release ビルドで 5 秒、debug ビルドでは契約テストが 30 秒、自作の例題（提出形は常に `-O` でビルドする）が 1 回の実行につき 10 秒。

自作の例題の上限の入力は次のとおりで、出力の中身も検査する。

- `prime_factorize`: `Q = 2×10^5` で、`1..=200000`、`10^7` からの連番、全て `8388608`、全て `9999991`、全て 1、`10^7` 以下の乱数。
- `prime_divisors`: `10^12`、`10^12 − 1`、`999999999989`、約数の多い `735134400`・`6469693230`・`200560490130`・`963761198400`。

2026-12-20 に Linux（22 スレッド）、rustc 1.99.1 で測った値は次のとおり。

- `enumerate_primes`（`rustc --edition=2024 -O`）: 公式 10 ケースがすべて成功し、最長は約 1.8 秒。
- `prime_factorize` の上限の入力（`10^7` 付近の `2×10^5` 個）: 約 0.1 秒。
- `tests/prime_sieve.rs` の 27 テスト全体（release）: 約 0.85 秒。
- `prime_divisors` の上限の入力（提出形、1 回の実行）: 約 0.01 秒以下。

Nim 版の時間は、Rust 版に対して次の比だった（1 コアに固定、Core Ultra 7 155H、`nim cpp -d:release`、他の処理と並行）。

| 処理 | 比 |
|---|---|
| $5 \times 10^7$ までの列挙・ $10^7$ の篩の構築 | 1.3〜1.4 |
| $10^7$ 付近の $2 \times 10^5$ 個の分解 | `BitSieve` 1.5、`SpfSieve` 2.0。差は主に結果の `seq` の確保とみられる |
