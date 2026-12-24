# 有限体の内部

[`Fp`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

- 四則と複合代入は、右辺が `Fp<P>`・`usize`・`isize` のときと、左辺が `usize`・`isize` のときに実装する。
- `Sum`・`Product` は値と参照の両方に、`From<T>` はすべてのプリミティブ整数型に実装する。ほかに `Clone`・`Copy`・`PartialEq`・`Eq`・`Hash`・`PartialOrd`・`Ord`・`Default`・`Display`・`Debug`・`FromStr` を実装する。
- [`Zero`](../algebra/README.md)・[`One`](../monoid/README.md) を実装しているので、`Additive<Fp<P>>`・`Multiplicative<Fp<P>>` を使える。
- `Ord` は `Eq` と矛盾しない。別の順序が必要な場合は、`sort_by` などに比較関数を渡すか、提出側で newtype を定義する。

## Nim での対応

- `new` は `init`、`MODULUS`・`ZERO`・`ONE` は `modulus`・`zero`・`one` に当たる。`value` と `modulus` は `int` を返す。
- 法は型を使った時点で検査するので、`nim check` でも、`var x: Fp[4]` のような宣言だけでもエラーになる。

## 正しさと計算量

代表元 $0 \le x < P$ を 32 ビットの符号なし整数で保持する。

| 演算 | オーバーフローしない理由 |
|---|---|
| `+`・`-` | $x + y < 2P < 2^{32}$ 、 $x + P - y < 2^{32}$ |
| `*` | 64 ビットで積をとる。 $xy < P^2 < 2^{62}$ |
| `inv`・`/` | 拡張ユークリッドの係数の絶対値は $P$ 以下 |
| 整数からの変換 | Rust では 128 ビットで計算する |

`inv` は拡張ユークリッドの互除法を使う。 $(a, u) = (x, 1)$ 、 $(b, v) = (P, 0)$ から始め、 $a \equiv ux$ 、 $b \equiv vx \pmod P$ を保ったまま $(a, b) \leftarrow (b, a - qb)$ （ $q = \lfloor a / b \rfloor$ ）と係数を更新する。 $b = 0$ で止まったとき $a = \gcd(x, P)$ である。 $P$ が素数で $0 < x < P$ なので $\gcd(x, P) = 1$ となり、 $ux \equiv 1 \pmod P$ から $u \bmod P$ が逆元になる。

`inv_fermat` はフェルマーの小定理 $x^{P-1} \equiv 1 \pmod P$ から $x^{P-2}$ を逆元とする。 $x = 0$ では $x^{P-2} = 0$ になるが、`inv` と挙動をそろえるため失敗させる。

## 設計の判断

- **法の検査:** 素数判定は $\sqrt P$ までの試し割りで、 $P = 2^{31} - 1$ でも約 46,000 回の除算で済む。Rust では単相化の後に検査するため、`cargo check` ではエラーにならない（rustc 1.99.1 で確認）。
- **合成数や実行時の法:** 零因子があり体にならない。`Fp` は将来 `Field` トレイトを実装する体の型とするので、必要になったら別の型にする。
- **乗算の高速化:** $P$ が定数なので、コンパイラは除算を乗算とシフトに置き換える。Montgomery 乗算や Barrett 乗算に替えると速くなる可能性があるが、[行列の積](../../examples/library_checker_matrix_product.md)の上限ケースで十分な速度が出ているので採らない。乗算が支配的な問題で遅い場合に、計測して検討する。
- **含めていない操作:** 参照どうしの演算（`&a + &b`）、`usize`・`isize` 以外の整数との演算、`pow` メソッド。

## 検証条件

以下は Rust 版について書く。Nim 版でも、整数型とトレイトに関わるものを除いて同じ条件を確かめる。

- 全探索: `P ∈ {2, 3, 5, 7, 13}` の全ての組で、加算・減算・乗算・加法逆元を `i128` の愚直な剰余と、`Ord` を代表元の比較と比べる。除算は `(x / y) · y = x` で、複合代入は対応する二項演算の結果で確かめる。3 種の逆元の一致と、`usize`・`isize` との演算（`−2P` から `2P` の整数と、`usize::MAX`・`isize::MIN` など）も確かめる。
- 上限付近の固定ケース: `P = 2147483647`・`1000000007`・`998244353` で、`0`・`1`・`2`・`P/2`・`P − 2`・`P − 1` の組を確かめる。全ての整数型の最小値・最大値とその隣、`−1`・`0`・`1` からの変換を、これら 3 つの法と `P = 2` で `i128`・`u128` の愚直な剰余と比べる。表示とハッシュも確かめる。
- 乱択: 上の 3 つの法でシード `0x2545f4914f6cdd1d` の `XorShift` から 100,000 組を生成し、愚直な計算と比べる。失敗時は法・シード・ケース番号と入力を表示する。
- べき乗: `binary_pow_mul`・`BinaryPower::new_mul` が愚直な繰り返し乗算と一致すること、フェルマーの小定理を確かめる。底はシード付きの乱択で選び、失敗時は法・シード・ケース番号・底・指数を表示する。
- panic: 0 の逆元、0 による除算、`0`・`P`・`−P` の整数による除算。
- コンパイル時検査: `P = 1`・`4`・`1000000000`・`2^31`・`2147483659`（`2^31` 以上の素数）で値を作るとコンパイルエラーになることを、`src/lib.rs` の `compile_fail` の doctest で確かめる。
- 文字列からの変換: `0`、`998244352`、`998244353`（0）、`-1`（998244352）、`+5`、`-998244353`（0）、100 桁の数字の列（独立に計算した余りと比べる）、`Fp<2>` での `1` と `-1`。空文字列・`-`・`+`・`1a`・` 1`・`1.0` で `Err`。`sc.read::<Fp<998244353>>()` と `let x: Fp<998244353> = sc.read();` で読める。
- 文字列からの変換の乱択: ランダムな符号付き整数の文字列（`i128` の範囲と、それを超える桁数）を、`From<i128>` や独立に書いた余りの計算と比べる。

## 検証の方法と結果

提出形は[行列の積](../../examples/library_checker_matrix_product.md)で確かめる。手順は [Library Checker で検証する](../../tools/library-checker.md)を参照する。

```bash
# Rust
cargo test --test prime_field
cargo test --doc
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact matrix_product

# Nim
nim r --hints:off nim/tests/run.nim test_prime_field
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim matrix_product
```

Nim 版の時間は、200 次の行列の積で Rust 版の 1.1 倍、`inv` で 1.3 倍、`invFermat` で 0.5 倍だった（1 コアに固定、Core Ultra 7 155H、`nim cpp -d:release`、他の処理と並行）。
