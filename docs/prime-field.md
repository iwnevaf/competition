# 素数を法とする有限体

`Fp<P>` は素数 `P` を法とする有限体 `Z/PZ` の要素で、四則演算を通常の演算子で書ける。仕様は #30 で決めた。

```rust
use competition::{BinaryPower, Fp, binary_pow_mul};

type Mint = Fp<998244353>;

let a = Mint::new(-1); // 998244352
assert_eq!((a + 2usize).value(), 1);
assert_eq!(Mint::new(3) / Mint::new(3), Mint::ONE);
assert_eq!(binary_pow_mul(Mint::new(2), 10).value(), 1024);

let mut powers = BinaryPower::new_mul(Mint::new(3));
assert_eq!(powers.pow(4).value(), 81);
```

## 法の範囲と検査

`P` は素数かつ `P < 2^31` でなければならない。998244353・1000000007・2147483647（`2^31 − 1`）を含む。条件はコンパイル時に検査し、満たさない `P` で値を作る（`new`・`From`・`ZERO`・`ONE`・`MODULUS`・`Default`）とコンパイルエラーになる。素数判定は √P までの試し割りで、`P = 2^31 − 1` でも約 46,000 回の除算で済む。

検査は単相化の後に行うため、`cargo check`（rust-analyzer の既定の検査も同じ）ではエラーにならず、`cargo build`・`cargo test` で報告される（rustc 1.99.1 で確認）。

合成数の法では零因子があり体にならない。`Fp` は将来 `Field` トレイトを実装する体の型とするので、合成数の法や実行時に決まる法を扱う型を作る場合は別の型にする。

## 表現と演算

代表元 `0 <= x < P` を `u32` で保持し、どの演算の後もこの範囲に正規化する。`value()` は代表元を返し、`Display`・`Debug` も代表元を出力する。

| 演算 | 計算量 | オーバーフローしない理由 |
|---|---|---|
| `+`・`-`・単項 `-` | `O(1)` | `x + y < 2P < 2^32`、`x + P − y < 2^32` |
| `*` | `O(1)` | `u64` で積をとる。`x · y < P^2 < 2^62` |
| `inv`・`checked_inv`・`/` | `O(log P)` | 拡張ユークリッドの係数の絶対値は `P` 以下で、`i64` に収まる |
| `inv_fermat` | `O(log P)` | 乗算のみ |
| `Sum`・`Product` | 要素数に線形 | 空なら `ZERO`・`ONE` |

- 整数からの変換 `From`・`new` はすべてのプリミティブ整数型に対応し、数学的な剰余 `v mod P` を返す。負の値も `[0, P)` に写す。`u128`・`i128` で計算するので、`i64::MIN` や `u128::MAX` でもオーバーフローしない。
- `usize`・`isize` とは `+ - * /` と複合代入で演算できる。整数側は `From` で写してから演算するので、結果は `Fp::new(v)` を使った場合と等しい。他の整数型とは `Fp::new` で変換してから演算する。
- 0 の逆元は存在しない。`inv`・`inv_fermat`・`/`（除数が 0、または `P` の倍数の整数）は release ビルドでも panic する。`checked_inv` は `None` を返す。
- `Ord` は代表元の大小で比べる。この順序は `Eq` と矛盾しない。Rust ではトレイトの実装を `use` で選べないので、別の順序が必要な場合は `sort_by` などに比較関数を渡すか、提出側で newtype（`struct Key(Fp<P>)`）を定義して `Ord` を実装する。逆順は `std::cmp::Reverse` で扱える。
- `One` を実装しているので、[モノイド](monoid.md) の `Multiplicative<Fp<P>>` を通じて [繰り返し二乗法](binary-power.md) の `binary_pow_mul`・`BinaryPower::new_mul` が使える。`ZERO` の 0 乗は `ONE` になる。

## 逆元の正しさ

`inv` は拡張ユークリッドの互除法を使う。`(a, u) = (x, 1)`、`(b, v) = (P, 0)` から始め、`a ≡ u·x`・`b ≡ v·x (mod P)` を保ったまま `(a, b) ← (b, a − q·b)`（`q = ⌊a / b⌋`）と係数を更新する。`b = 0` で止まったとき `a = gcd(x, P)` である。`P` が素数で `0 < x < P` なので `gcd(x, P) = 1` となり、`u·x ≡ 1 (mod P)` から `u mod P` が逆元になる。

`inv_fermat` はフェルマーの小定理 `x^(P−1) ≡ 1 (mod P)`（`x ≢ 0`）から `x^(P−2)` を逆元とする。`P` が素数であることに依存し、繰り返し二乗法で `P − 2` のビット長に比例する回数だけ乗算する。テストで `inv` と一致することを確かめているが、通常は `inv` を使う。`x = 0` では `x^(P−2) = 0` になるが、`inv` と挙動をそろえるため panic させる。

## 改善の余地

乗算は `u64` の積を定数 `P` で割った余りで求める。`P` が定数なので、コンパイラは除算を乗算とシフトに置き換える。Montgomery 乗算や Barrett 乗算に替えると速くなる可能性があるが、初版では採らない。[Matrix Product](#検証) の上限ケースで十分な速度が出ている。行列積や畳み込みのように乗算が支配的な問題で遅い場合に、計測して検討する。

ほかに、参照どうしの演算（`&a + &b`）、`usize`・`isize` 以外の整数との演算、`pow` メソッドは初版に含めていない。

## 検証

[テスト](../tests/prime_field.rs) で次を確かめる。

- 全探索: `P ∈ {2, 3, 5, 7, 13}` の全ての組で、四則演算・加法逆元・複合代入・`Ord` を `i128` の愚直な剰余と比べる。3 種の逆元の一致と、`usize`・`isize` との演算（`−2P` から `2P` の整数と、`usize::MAX`・`isize::MIN` など）も確かめる。
- 上限付近の固定ケース: `P = 2147483647`・`1000000007`・`998244353` で、`0`・`1`・`2`・`P/2`・`P − 2`・`P − 1` の組と、各整数型の最小値・最大値などからの変換を確かめる。表示とハッシュも確かめる。
- 乱択: 上の 3 つの法でシード `0x2545f4914f6cdd1d` の `XorShift` から 100,000 組を生成し、愚直な計算と比べる。失敗時は法・シード・ケース番号と入力を表示する。
- べき乗: `binary_pow_mul`・`BinaryPower::new_mul` が愚直な繰り返し乗算と一致すること、フェルマーの小定理を確かめる。
- panic: 0 の逆元、0 による除算、`0`・`P`・`−P` の整数による除算。
- コンパイル時検査: `P = 1`・`4`・`1000000000`・`2^31`・`2147483659`（`2^31` 以上の素数）で値を作るとコンパイルエラーになることを、`src/prime_field.rs` の `compile_fail` の doctest で確かめる。

提出形は [Matrix Product](https://judge.yosupo.jp/problem/matrix_product)（問題 ID `matrix_product`、法 998244353）の [提出例](../examples/library_checker_matrix_product.rs) で確かめる。手順は [Library Checker で検証する](library-checker.md) を参照する。
