# 座標圧縮の内部

[`compress`・`CoordinateCompression`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

`CoordinateCompressionExt` は、すべての `Iterator` に実装し、自由関数 `compress` に委譲する。

```rust
pub trait CoordinateCompressionExt: Iterator {
    fn compress(self) -> (Vec<usize>, CoordinateCompression<Self::Item>)
    where
        Self: Sized,
        Self::Item: Ord;
}
```

`CoordinateCompression` は `FromIterator`・`Default`・`Clone`・`Debug`・`PartialEq`・`Eq` も実装する。

## Nim での対応

- `values` には、`iter` を呼べる値（`seq`・配列・遅延イテレータなど）を渡せる。
- 値の順序は `<` だけで決める。`a < b` でも `b < a` でもない値を等しいとみなす。
- ソートは自前の安定なマージソートにした。`std/algorithm` の `sort` は比較を間接呼び出しするので、Rust 版と比べて `compress` が約 4 倍、`initCoordinateCompression` が約 8 倍遅かった。

## 正しさと計算量

- 前処理は 1 回の安定ソートで、キャッシュはない。等しい要素の中では入力の順に並ぶので、先頭が最初の要素になる。
- `compress` は、Rust では添字を値でソートして順位を振り、各値の最初の要素を表に移す。`T: Clone` は要らない。
- 照会は標準の `slice::partition_point`（Nim では [SortedTable](../sorted-table/internals.md) と共通の、分岐のない二分探索）で行う。`lower_bound(x)` は、順位に対する `first_true(0..k, |r| c[r] >= x)` と等しい。
- 構築中のメモリは $O(n)$ 、保持するメモリは $O(k)$ 。

## 検証条件

両方の言語で、次を確かめる。

- 固定ケース: 空入力、全部同じ、全部異なる、負数と `i64` の端、`String` を `&str` で引くこと、`(値, id)` の組、`lower_bound`・`upper_bound` を含まれる値・含まれない値・最小値より小さい値・最大値より大きい値に対して呼ぶこと、`value` の範囲外パニック、等しい要素のうち最初のものが残ること。
- 二分探索との照合: `lower_bound`・`upper_bound` が、順位に対する `first_true` の読み替えと一致する。
- 乱択: 小さな範囲の値列（500 通りのシード）を、ソートと `dedup` の愚直解と比較する。`compress`・`new`・`collect` の結果の一致、`value(ranks[i])` と入力の一致、`rank`・`lower_bound`・`upper_bound` と線形走査の一致を確かめる。失敗時には `seed` が表示される。
- 大きな入力: 50 万個の整数（値の範囲 `0..10^9`）で、`compress` と全要素の `rank` を、それぞれ 5 秒以内に終える。

`&str` での照会は Rust だけ、アラインメントの大きい型と複製できない型は Nim だけで確かめる。

## 検証の方法と結果

提出形は[区間に現れる値の種類数](../../examples/library_checker_static_range_count_distinct.md)で確かめる。各公式入力を 10 秒に制限し、公式チェッカーで判定する。

```bash
cargo test --test coordinate_compression
nim r --hints:off nim/tests/run.nim test_coordinate_compression
nim r --hints:off nim/tests/run.nim asan test_coordinate_compression
```

```bash
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact static_range_count_distinct
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim static_range_count_distinct
```

Rust 版の大きな入力のテスト全体は、4 コアの環境で、既定のビルドが約 0.7 秒、`--release` が約 0.07 秒だった。

### Rust 版と Nim 版の比較

カウントテーブルの結果も、同じ条件で計測したのでここに載せる。

50 万個の `int`（`0 .. 10^9` の乱数）での計測。単位はミリ秒で、環境は [SortedTable の計測](../sorted-table/internals.md#設計の判断)と同じ。

| 処理 | Rust | Nim | 比 |
|---|---:|---:|---:|
| `compress` | 23.0 | 39.8 | 1.7 |
| `initCoordinateCompression` | 8.5 | 25.2 | 3.0 |
| 全要素の `rank` | 15.4 | 23.4 | 1.5 |
| `countTable` | 65.7 | 62.6 | 1.0 |
| `countTableDense` | 0.8 | 0.8 | 1.0 |
| `countTable` と全要素の `remove` | 176 | 150 | 0.8 |

2 倍を超えるのは `initCoordinateCompression` だけである。時間のほとんどがソートで、Rust の標準のソートとの差がそのまま出る。50 万個で 25 ミリ秒なので、これ以上は手を入れない。
