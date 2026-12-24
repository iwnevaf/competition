# 座標圧縮

大小の順序がある値の列を、昇順の順位 $0, 1, \dots, k - 1$ （ $k$ は異なる値の個数）に置き換える。値の範囲が大きくても、順位は配列やデータ構造の添字に使える。

**使い分け:** 値ごとの個数だけが欲しいなら[カウントテーブル](../count-table/README.md)を使う。列がすでに整列していて、境界を 1 回だけ探すなら[二分探索](../binary-search/README.md)で足りる。

- ソース: [Rust](../../../src/coordinate_compression.rs) · [Nim](../../../nim/src/competition/coordinate_compression.nim)
- 内部: [トレイト、正しさ、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [区間に現れる値の種類数](../../examples/library_checker_static_range_count_distinct.md) | `compress`・`len` |
| [転倒数](../../examples/fenwick_inversion.md) | `compress`・`len` |
| [増加部分列の重みの最大値](../../examples/fenwick_max_increasing_sum.md) | `compress`・`len` |

```rust
use competition::compress;

let (ranks, table) = compress([30, 10, 20, 10]);
assert_eq!(ranks, [2, 0, 1, 0]);
assert_eq!(table.values(), [10, 20, 30]);
assert_eq!(table.lower_bound(&15)..table.upper_bound(&30), 1..3);
```

```nim
import competition

let (ranks, table) = [30, 10, 20, 10].compress
doAssert ranks == @[2, 0, 1, 0]
doAssert table.values == @[10, 20, 30]
doAssert (table.lowerBound(15), table.upperBound(30)) == (1, 3)
```

## 状態

表 `c` は、値の列 $v = (v_0, \dots, v_{n-1})$ に現れる異なる値を、昇順に並べた列を表す。

$$
c = (c_0, c_1, \dots, c_{k-1}), \qquad c_0 < c_1 < \dots < c_{k-1}
$$

- $c_r$ の添字 $r$ を、値 $c_r$ の**順位**と呼ぶ。表は、作った後は変わらない。
- 大小が等しい値は 1 つにまとめる。等しくても区別できる値では、 $v$ で最初に現れたものを残す。
- 同じ値を区別したいときは、`(値, 番号)` の組にしてから渡す。
- 浮動小数点数は、Rust では渡せない（`Ord` がない）。Nim でも `NaN` を含む列は渡さない。

計算量は、比較を $O(1)$ とした場合の値である。

## 構築

| 操作 | Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 順位と表 | `compress(v)`、`v.into_iter().compress()` | `v.compress` | $c_{r_i} = v_i$ となる順位の列 $(r_0, \dots, r_{n-1})$ と、表 `c` の組 | $O(n \log n)$ |
| 表だけ | `CoordinateCompression::new(v)`、`v.into_iter().collect()` | `initCoordinateCompression(v)` | 表 `c` | $O(n \log n)$ |

- 空の列からは、空の表ができる。
- **Rust:** メソッドの形で呼ぶには `use competition::CoordinateCompressionExt;` が要る。

```rust
pub fn compress<T: Ord>(
    values: impl IntoIterator<Item = T>,
) -> (Vec<usize>, CoordinateCompression<T>);
fn compress(self) -> (Vec<usize>, CoordinateCompression<Self::Item>);  // CoordinateCompressionExt

pub struct CoordinateCompression<T> { /* 非公開 */ }
pub fn new(values: impl IntoIterator<Item = T>) -> Self;
```

```nim
type CoordinateCompression*[T] = object
proc initCoordinateCompression*[C](values: C): auto    # CoordinateCompression[T]
proc compress*[C](values: C): auto                     # (seq[int], CoordinateCompression[T])
```

## 照会

| 操作 | Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 個数 | `c.len()` | `c.len` | $k$ | $O(1)$ |
| 空か | `c.is_empty()` | `c.isEmpty` | $k = 0$ か | $O(1)$ |
| 順位から値 | `c.value(r)` | `c.value(r)` | $c_r$ | $O(1)$ |
| 値の列 | `c.values()` | `c.values` | $(c_0, \dots, c_{k-1})$ | $O(1)$ |
| 値から順位 | `c.rank(&x)` | `c.rank(x)` | $c_r = x$ となる $r$ を `Some`・`some` で返す。なければ `None`・`none` | $O(\log k)$ |
| $x$ 以上の最初 | `c.lower_bound(&x)` | `c.lowerBound(x)` | $\min \lbrace r \mid c_r \ge x \rbrace$ 。なければ $k$ | $O(\log k)$ |
| $x$ より大きい最初 | `c.upper_bound(&x)` | `c.upperBound(x)` | $\min \lbrace r \mid c_r > x \rbrace$ 。なければ $k$ | $O(\log k)$ |

- `lower_bound`・`upper_bound` には、表にない値も渡せる。 $lo \le x \le hi$ を満たす値の順位は、`lower_bound(lo)` 以上 `upper_bound(hi)` 未満になる。
- `value` は $0 \le r < k$ とする。それ以外では、Rust ではパニックし、Nim では `Defect` になる。
- **Rust:** `String` の表は、`c.rank("fig")` のように `&str` で引ける。

```rust
pub fn len(&self) -> usize;
pub fn is_empty(&self) -> bool;
pub fn value(&self, rank: usize) -> &T;
pub fn values(&self) -> &[T];
pub fn rank<Q>(&self, value: &Q) -> Option<usize>
where
    T: Borrow<Q>,
    Q: Ord + ?Sized;
pub fn lower_bound<Q>(&self, value: &Q) -> usize   // 境界は rank と同じ
pub fn upper_bound<Q>(&self, value: &Q) -> usize   // 境界は rank と同じ
```

```nim
proc len*[T](cc: CoordinateCompression[T]): int
proc isEmpty*[T](cc: CoordinateCompression[T]): bool
proc value*[T](cc: CoordinateCompression[T]; rank: int): lent T
proc values*[T](cc: CoordinateCompression[T]): lent seq[T]
proc rank*[T](cc: CoordinateCompression[T]; value: T): Option[int]
proc lowerBound*[T](cc: CoordinateCompression[T]; value: T): int
proc upperBound*[T](cc: CoordinateCompression[T]; value: T): int
```
