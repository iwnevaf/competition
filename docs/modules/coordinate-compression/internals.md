# 座標圧縮

任意の `Ord` な値を、昇順の順位 `0..k`（`k` は異なる値の個数）に直す。値の範囲が大きくても、順位は配列の添字に使えるので、[カウントテーブル](../count-table/README.md)の配列版・累積和・BIT などと組み合わせられる。[Library Checker の Static Range Count Distinct](https://judge.yosupo.jp/problem/static_range_count_distinct)

## 使い方

```rust
use competition::{BinarySearchRangeExt, CoordinateCompressionExt, CountTableExt, compress};

// 入力の各要素の順位と、順位の表を一度に得る。
let (ranks, comp) = compress([30, 10, 20, 10]);
assert_eq!(ranks, [2, 0, 1, 0]);
assert_eq!(comp.values(), [10, 20, 30]);
assert_eq!(comp.value(1), &20);

// イテレーターチェーンの末尾でも呼べる。順位を配列で数える。
let counts = [30, 10, 20, 10].into_iter().compress().0.into_iter().count_table_dense(3);
assert_eq!(counts, [2, 1, 1]);

// 値から順位を引く。含まれない値は None。
assert_eq!(comp.rank(&20), Some(1));
assert_eq!(comp.rank(&25), None);

// 値の閉区間 [15, 30] に入る順位の範囲。
let (comp_from, comp_to) = (comp.lower_bound(&15), comp.upper_bound(&30));
assert_eq!((comp_from, comp_to), (1, 3));
// 二分探索で書いた同じ意味。
assert_eq!(comp_from, (0..comp.len()).first_true(|i| *comp.value(i) >= 15));
assert_eq!(comp_to, (0..comp.len()).first_true(|i| *comp.value(i) > 30));
```

`CoordinateCompression::new(values)` は表だけを作る。`collect::<CoordinateCompression<_>>()` も同じ結果になる。`String` の表は、`comp.rank("fig")` のように借用した `&str` で引ける。

## 契約と選択

- **重複を除いた順位:** 同じ値（`Ord` で等しい要素）は 1 つにまとめ、順位 `0..k` を隙間なく振る。同じ値を区別したいとき（たとえばクエリの時刻）は、入力の時点で `(値, id)` の組にする。`compress([(5, 0), (3, 1), (5, 2)])` の順位は `[1, 0, 2]` になる。
- **等しい要素の代表:** `Ord` で等しいが区別できる要素があるときは、入力で最初のものを表に残す。
- **`compress` は `T: Clone` を要らない:** 添字を値でソートして順位を振り、各値の最初の要素を表に移す。
- **`lower_bound` と `upper_bound`:** 二分探索の `first_true` と同じ契約に従う。表に含まれない値にも使える。
  - `lower_bound(&x)` は `first_true(0..len(), |i| *value(i) >= x)` と等しい。`x` 以上の最小の順位で、無ければ `len()`。
  - `upper_bound(&x)` は `first_true(0..len(), |i| *value(i) > x)` と等しい。`x` より大きい最小の順位で、無ければ `len()`。
  - 値の閉区間 `[lo, hi]` に入る順位は `lower_bound(&lo)..upper_bound(&hi)`。
  - 実装は標準の `slice::partition_point`。`first_true` を使わずに同じ結果が得られるので、このモジュールだけでも使える。
- **`value(rank)`:** `rank >= len()` でパニックする。
- `f64` のように `Ord` を満たさない型は対象外とする。整数や文字列などに直してから渡す。

## 計算量

`n` を入力の個数、`k` を異なる値の個数とする。比較は定数時間とする。

| 操作 | 時間 | メモリ |
|---|---|---|
| `new`・`compress` | `O(n log n)` | 一時 `O(n)`、保持 `O(k)` |
| `rank`・`lower_bound`・`upper_bound` | `O(log k)` | — |
| `value`・`len`・`is_empty`・`values` | `O(1)` | — |

前処理は 1 回のソートで、キャッシュはない。

## 検証

テストは `tests/coordinate_compression.rs` にある。

- 固定ケース: 空入力、全部同じ、全部異なる、負数と `i64` の端、`String` を `&str` で引くこと、`(値, id)` の組、`lower_bound`・`upper_bound` を含まれる値・含まれない値・最小値より小さい値・最大値より大きい値に対して呼ぶこと、`value` の範囲外パニック、等しい要素のうち最初のものが残ること。
- 二分探索との照合: `lower_bound`・`upper_bound` が、順位に対する `first_true` の読み替えと一致する。
- 乱択: 小さな範囲の値列（500 通りのシード）を、ソートと `dedup` の愚直解と比較する。`compress`・`new`・`collect` の結果の一致、`value(ranks[i])` と入力の一致、`rank`・`lower_bound`・`upper_bound` と線形走査の一致を確かめる。失敗時には `seed` が表示される。
- 大きな入力: `n = 500,000` 個の整数（値の範囲 `0..10^9`）で、`compress` と全要素の `rank` を、それぞれ 5 秒以内に終えることを確認する。時間上限は余裕を持たせた値で、`cargo test` の既定のビルドと `--release` のどちらでも通る。測定環境（4 コア）では、このテスト全体で既定のビルドが約 0.7 秒、`--release` が約 0.07 秒だった。比較回数は数えていない。
- 仕様 Issue の `solve` 案（配列での集計・各要素の順位・順位から値への復元・閉区間の順位の範囲・`(値, id)`）も、このテストと上の使用例で動かしている。

## 提出形の検証

[提出例](../../../examples/library_checker_static_range_count_distinct.rs)は Mo のアルゴリズムで区間 `[l, r)` の異なる値の個数を答える。値は最大 `10^9` なので、`compress` で値を順位 `0..k` に直し、窓の回数を長さ `k` の配列で持つ。同じ問題を、カウントテーブルで順位の表を作る提出例でも検証している（[カウントテーブル](../count-table/README.md)の「提出形の検証」）。

[Library Checker で検証する](../../tools/library-checker.md) の手順で上流を取得し、ケースを生成する。

```
python3 .library-checker/problems/generate.py -p data_structure/static_range_count_distinct
```

同じ手順の環境変数を指定し、次のテストを実行する。

```
cargo test --test library_checker -- --ignored --exact static_range_count_distinct
```

テストは doc コメントを省いた単一ファイルを `rustc --edition=2024 -O` でコンパイルし、各公式入力を 10 秒に制限して実行して、公式チェッカーで出力を確認する。
