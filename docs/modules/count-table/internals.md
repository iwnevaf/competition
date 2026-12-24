# カウントテーブルの内部

[`CountTable`・`count_table_dense`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

- `CountTableExt` は、すべての `Iterator` に実装し、`count_table`・`count_table_dense` に委譲する。
- `CountTable<K>` は、[コレクションの操作別トレイト](../collection/README.md)のうち `CollectionTypes`（`Key = K`、`Value = usize`）・`LenExt`・`IsEmptyExt`・`HasKeyExt`・`LookupExt`・`EntriesExt`・`SetExt`・`AddAtExt`・`InsertIfAbsentExt`・`EraseExt`・`ClearExt` を実装する。
- `FromIterator`・`Extend`・`IntoIterator`・`Default`・`Clone`・`Debug`・`PartialEq`・`Eq` も実装する。

## Nim での対応

[`SortedTable`](../sorted-table/README.md) の上に作る。`for x in v: t.add(x)` で足りるので、`extend` に当たるものは用意しない。

## 設計の判断

- **回数 0 のキーを保持しない:** 同じ多重集合は、作り方によらず等しくなり、`distinct` と走査が回数 1 以上のキーだけを見る。
- **裏のデータ構造:** 疎な表の裏は `BTreeMap` にした。キーの昇順が決まっていて出力が再現でき、ハッシュ衝突を狙った入力にも左右されないためである。`HashMap` 版は作っていない。
- **配列には専用の型を作らない:** 増減は、返された `Vec` に対して `cnt[v] += 1` と書ける。
- **`remove` は失敗してもパニックしない:** 窓の更新のように引く対象が必ずある処理では、戻り値を無視できる。

## 検証条件

両方の言語で、次を確かめる。

- 固定ケース: 空入力、1 要素、全部同じ、全部異なる、`add_many(_, 0)`、`remove` の `true` / `false`、回数 0 になったキーが `distinct`・`iter`・`==` から消えること、`mode` の同数、`String` のキーを `&str` で引くこと、`size` 超過のパニック。
- 乱択: 値の範囲が小さい `add` / `add_many` / `remove` の操作列（300 通りのシード）を、`Vec` で持つ愚直な多重集合と各ステップで比較する。配列と疎な表の `count` の一致も確かめる。失敗時には `seed` と `step` が表示される。
- 大きな入力: 50 万個の入力で、疎な表（値の範囲 `0..10^9`）と配列（値の範囲 `0..n`）の構築と、疎な表の全要素の `remove` を、それぞれ 5 秒以内に終える。

`&str` での照会は Rust だけで確かめる。共通操作と固有操作を混ぜた場合は、[コレクションの操作別トレイト](../collection/internals.md)の検証で確かめる。

## 検証の方法と結果

提出形は[区間に現れる値の種類数](../../examples/library_checker_static_range_count_distinct.md)の「カウントテーブルを使う解法」で確かめる。各公式入力を 10 秒に制限し、公式チェッカーで判定する。

```bash
cargo test --test count_table --test collection
nim r --hints:off nim/tests/run.nim test_count_table test_collection
nim r --hints:off nim/tests/run.nim asan test_count_table test_collection
```

```bash
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact static_range_count_distinct_count_table
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim static_range_count_distinct_count_table
```

Rust 版の大きな入力のテスト全体は、4 コアの環境で、既定のビルドが約 1.0 秒、`--release` が約 0.4 秒だった。Rust 版と Nim 版の比較は、[座標圧縮](../coordinate-compression/internals.md#rust-版と-nim-版の比較)と一緒に計測した。

Rust 版の `count_table` は `collection` と `chmin_chmax` に依存するので、`src/count_table.rs` だけではコンパイルできない。[展開処理](../../../tests/support/expand.rs)が依存先を補う。
