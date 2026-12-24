# モノイドの内部

[`Monoid`・`Multiplicative`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

- `One` は、プリミティブ整数型（`i8`〜`i128`、`isize`、`u8`〜`u128`、`usize`）と `Fp<P>`・`Rational`・`LazyRational` に実装している。
- `Multiplicative<T>` は、`T: One + Clone + Mul<Output = T>` のとき `Monoid` になる。サイズは 0 で、`op` は両辺を複製して乗算する。`Default`・`Clone`・`Copy`・`Debug` を持つ。

## Nim での対応

トレイトの代わりに `concept` を使う。`identity(m)` と `op(m, a, b)` を定義した型は、宣言しなくても `Monoid` に当てはまる。値の型は `identity(m)` の返り値の型から求め、`Value(M)` で得る。`one(T)` は型を受け取るテンプレートの多重定義とする。

## 設計の判断

モノイドは値の型ではなく、値の型と演算の組を表す型に実装する。

`op` は参照を受け取って新しい値を返す。利用側は保持している値を複製せずに演算でき、`Value: Clone` を要求しない。

次の案は採らなかった（#32）。

- 値の型にモノイドを実装する（`impl Monoid for T`）案: 一つの型に一つの演算しか持てず、単位元が文脈に依存する型を表せない。
- 演算を型で表し、関連関数で単位元を返す案: 入力から一辺を読む行列などの単位元を作れない。

`BinaryPower::new_mul`・`binary_pow_mul`（Nim では `initBinaryPowerMul`・`binaryPowMul`）は `Multiplicative` を渡す簡略形である。

## 検証条件

両方の言語で、次を確かめる。

- `Multiplicative`: 各整数型で単位元が 1 であること。最小値・0・1・最大値で左右の単位元。3 乗が型に収まる範囲の値の乱択で、結合則と左右の単位元。
- 非可換な演算で、`op` の左右の順序が保たれること。演算の回数とともに、[繰り返し二乗法](../binary-power/internals.md#検証条件)の検証で確かめる。

## 検証の方法と結果

```bash
cargo test --test monoid --test binary_power
nim r --hints:off nim/tests/run.nim test_monoid test_binary_power
```
