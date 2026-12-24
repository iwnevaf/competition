# モノイド

`Monoid` は「値の型と結合的な二項演算、その単位元」の組を表すトレイトで、[繰り返し二乗法](binary-power.md) などに演算を渡すときに使う。

```rust
pub trait Monoid {
    type Value;
    fn identity(&self) -> Self::Value;
    fn op(&self, a: &Self::Value, b: &Self::Value) -> Self::Value;
}
```

例題: [一点代入・区間の一次関数合成](examples/library_checker_point_set_range_composite.md)

## 契約

`Value` のうち、`m` の文脈で有効な値だけを扱う。たとえば下の `MatMul { size }` では、長さが `size * size` の `Vec<u64>` だけが有効な値で、それ以外の長さの値を渡したときの挙動は定めない。利用側は有効な値だけを渡し、実装側は `identity` と `op` の結果として有効な値を返す。

同じモノイドの値 `m` と有効な値 `a`・`b`・`c` について、次を満たす。可換性は仮定しない。

- 結合則: `m.op(&m.op(a, b), c) == m.op(a, &m.op(b, c))`
- 左右単位元: `m.op(&m.identity(), a) == a == m.op(a, &m.identity())`

`op(a, b)` は `a` を左、`b` を右に置いた演算である。文脈を `Cell` などで共有して後から変える場合、変更の前後は別のモノイドとして扱う。変更前の演算で求めた値を保持する `BinaryPower` は使い回さず、作り直す。アルゴリズムはこの順序を保って演算するため、行列積や写像の合成のような非可換な演算も使える。

## 設計

モノイドは値の型ではなく、値の型と演算の組を表す型に実装する。単位元や演算が実行時の文脈を必要とする場合は、その値に文脈を持たせる。たとえば行列積では、一辺 `size` を持つ型を定義すれば、入力から読んだ一辺に応じた単位行列を `identity` で作れる。

```rust
use competition::{Monoid, binary_pow};

/// 値は一辺 `size` の正方行列を行優先で並べたもので、長さは `size * size`。
struct MatMul {
    size: usize,
}

impl Monoid for MatMul {
    type Value = Vec<u64>;

    fn identity(&self) -> Vec<u64> {
        (0..self.size * self.size)
            .map(|index| u64::from(index / self.size == index % self.size))
            .collect()
    }

    fn op(&self, a: &Vec<u64>, b: &Vec<u64>) -> Vec<u64> {
        let size = self.size;
        (0..size * size)
            .map(|index| {
                let (row, column) = (index / size, index % size);
                (0..size).map(|k| a[row * size + k] * b[k * size + column]).sum()
            })
            .collect()
    }
}

let fibonacci = vec![1, 1, 1, 0];
assert_eq!(binary_pow(fibonacci, 10, MatMul { size: 2 }), vec![89, 55, 55, 34]);
```

`op` は参照を受け取って新しい値を返す。利用側は保持している値を複製せずに演算でき、`Value: Clone` を要求しない。

次の案は採らなかった（#32）。

- 値の型にモノイドを実装する（`impl Monoid for T`）案: 一つの型に一つの演算しか持てず、単位元が文脈に依存する型を表せない。
- 演算を型で表し、関連関数で単位元を返す案: 入力から一辺を読む行列などの単位元を作れない。

## 乗法

乗法は頻出するため、次を用意している。

- `One`: 乗法単位元 `one()` を返すトレイト。プリミティブ整数型（`i8`〜`i128`、`isize`、`u8`〜`u128`、`usize`）に実装している。提出側の型にも実装できる。
- `Multiplicative<T>`: `T: One + Clone + Mul<Output = T>` に対するモノイド。サイズ 0 の型で、`Multiplicative::new()` で作る。`op` は両辺を複製して `Mul` を呼び、`identity` は `T::one()` を返す。オーバーフロー時の挙動は `T` の乗算に従う。

`BinaryPower::new_mul`・`binary_pow_mul` は `Multiplicative` を渡す簡略形である。

## 検証

[テスト](../tests/monoid.rs) では、各整数型の `Multiplicative` について、`one()` が 1 であることと、最小値・0・1・最大値で左右単位元を確かめる。さらに、3 乗が型の最大値を超えない範囲の値を乱択し、結合則と左右単位元を確かめる。非可換な演算と演算回数の検証は [繰り返し二乗法のテスト](../tests/binary_power.rs) で行う。
