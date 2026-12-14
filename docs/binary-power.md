# 繰り返し二乗法

単発のべき乗には `binary_pow`、同じ底で複数の指数を処理する場合は `BinaryPower` を使う。演算は [モノイド](monoid.md) で渡す。整数などの乗算には、モノイドを渡さない簡略形 `binary_pow_mul`・`BinaryPower::new_mul` を使う。

```rust
use competition::{BinaryPower, Multiplicative, binary_pow, binary_pow_mul};

assert_eq!(binary_pow_mul(3_u64, 4), 81);
assert_eq!(binary_pow(3_u64, 4, Multiplicative::new()), 81);

let mut powers = BinaryPower::new_mul(3_u64);
assert_eq!(powers.pow(4), 81);
assert_eq!(powers.pow(2), 9);
```

| 呼び出し | 演算 |
|---|---|
| `BinaryPower::new(base, monoid)`・`binary_pow(base, exponent, monoid)` | `monoid` の `op` と `identity` |
| `BinaryPower::new_mul(base)`・`binary_pow_mul(base, exponent)` | `Multiplicative::<T>::new()` を渡した場合と同じ。`T: One + Clone + Mul<Output = T>` |

演算が結合的なら、行列など可換でない演算でも使える。結果は底を左から順に掛けた値 `a · a · … · a` に一致する。`op` は参照を受け取るため、表の値を複製せずに演算でき、値の型に `Clone` は要らない。行列の一辺のように演算が実行時の文脈を必要とする場合は、モノイドの値に持たせる。`BinaryPower` は二乗した値を保持するため、使い回す間は文脈（法など）を変えない。文脈が変わる場合は新しい `BinaryPower` を作る。底はモノイドの文脈で有効な値を渡す。行列積の提出例は [Pow of Matrix](https://judge.yosupo.jp/problem/pow_of_matrix)。

## 正しさ

表の先頭に底 `a` を置く。添字 `i` の値が `a^(2^i)` なら、その値を二乗した次の項は `a^(2^(i+1))` になる。指数を二進数で表し、立っているビットに対応する表の項を、単位元から始めて右から演算すると、指数の和が元の指数に一致する。指数が 0 のときは単位元が答えになる。

## 演算回数とメモリ

- 構築時は底とモノイドを保持し、演算は行わない。
- `pow` は呼び出しごとに `identity` を1回呼ぶ。指数が 0 なら `op` を呼ばずに単位元を返す。
- 正の指数のビット長を `L` とする。表の長さが `L` 未満のときだけ、不足した項を二乗（`op(x, x)`）で追加する。その後、立っているビットごとに1回 `op` を呼ぶ。
- `u64` の全域で表には底を含めて最大64要素入り、構造体を使い回す間の二乗は合計最大63回。`pow` は表を伸ばす場合があるため可変借用を取る。
- 自由関数も同じ表を使い、結果を返すときに表を破棄する。`op` と `identity` が定数時間なら、正の指数に対する自由関数の時間と一時的な追加メモリはともに `O(L)`。型によっては各値の生成と保持にかかるコストも考慮する。

## 検証

[Library Checker の手順](library-checker.md#pow-of-matrix-を検証する)で、行列の一辺が最大200、指数が最大 `10^18` の公式ケースを確認する。提出形は `monoid.rs` と `binary_power.rs` を展開して `rustc --edition=2024 -O` で単体コンパイルし、出力を公式チェッカーで照合する。時間上限は1ケース5秒。

固定底の計測は次のコマンドで再現できる。

```bash
cargo test --release --test binary_power measure_fixed_base_reuse -- --ignored --exact --nocapture
```

法97のアフィン変換 `x ↦ 37x + 19` の `10^18` 乗を `new_mul`・`binary_pow_mul` で最初に求め、その直下の20,000個の指数を順に処理した。各環境での1回の計測結果は次のとおり。全結果が一致した。

| 実装 | 環境 | 初回 | 表を再利用した20,000クエリ | 自由関数を20,000回 |
|---|---|---|---|---|
| `Mul` と単位元を渡す移行前の実装 | Linux x86_64、Intel Core Ultra 7 155H、Rust 1.99.1 | 約5 µs | 約5.1 ms | 約15.2 ms |
| `Monoid` を使う実装 | Linux x86_64、Intel Xeon 2.10GHz（4 コアの仮想環境）、Rust 1.97.0 | 約3 µs | 約3.7 ms | 約12.9 ms |

この入力では初回に59回二乗し、底を含めて60要素を保持する。再利用時に追加の二乗は発生しない。自由関数の場合は各クエリで59回二乗し、60要素の表を一時的に保持する。
