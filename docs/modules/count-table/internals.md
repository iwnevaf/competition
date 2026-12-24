# カウントテーブル

値ごとの出現回数を数える。キーの範囲が `0..m` と分かっているときは配列（`count_table_dense`）、任意の `Ord` なキーのときは疎な表（`CountTable`）を使う。どちらも、出現しないキーの回数は 0 として扱える。[Library Checker の Static Range Count Distinct](https://judge.yosupo.jp/problem/static_range_count_distinct)

## 使い方

```rust
use competition::{CountTable, CountTableExt, count_table};

// 疎な表。キーは Ord であればよい。
let table = count_table([5, 1, 5, 3]);
assert_eq!(table.count(&5), 2);
assert_eq!(table.count(&4), 0);
assert_eq!(table.mode(), Some((&5, 2)));
assert_eq!("listen".chars().count_table(), "silent".chars().count_table());

// 窓の更新のように、足したり引いたりする。
let mut window = CountTable::new();
window.add('a');
window.add_many('b', 2);
assert!(window.remove(&'b'));
assert!(!window.remove(&'z'));
assert_eq!(window.distinct(), 2);

// 値が 0..m と分かっているときは配列。
let cnt = [0_usize, 2, 2, 1].into_iter().count_table_dense(3);
assert_eq!(cnt, [1, 1, 2]);
```

自由関数 `count_table`・`count_table_dense` と、`CountTableExt` の同名のメソッドは同じ実装を呼ぶ。`CountTable` は `collect`・`extend` でも作れ、結果は同じ表になる。キーが `String` のときも、`count("a")` や `remove("a")` のように借用した型で引ける。

## 契約と選択

[コレクションの操作別トレイト](../collection/README.md)を使うと、`set(key, n)` で回数を上書きできる。0 を指定するとキーを削除する。`erase(&key)` はそのキーの全件を削除し、削除前の回数を `Option<usize>` で返す。`len()` は `distinct()` と同じで、`clear()` は総数と種類数をともに 0 にする。どの操作でも総数が `usize` に収まることを前提とする。

- **回数 0 のキーは保持しない。** `remove` で 0 になったキーは表から消えるので、`distinct`・`iter`・`==` は回数が 1 以上のキーだけを見る。同じ多重集合は、作り方（`add` と `remove` の順序）によらず `==` になる。
- `remove` は、回数が 1 以上のキーを 1 減らして `true` を返す。回数 0 のキーには何もせず `false` を返し、パニックしない。窓の更新のように引く対象が必ずある処理では戻り値を無視できる。
- `add_many(key, 0)` は何もしない。回数と `total` は `usize` に収まる前提とし、溢れたときは `usize` の加算に従う。
- `mode` は最大回数のキーと回数を返す。同数のときは最小のキーを返すので、出力が決定的になる。表が空なら `None`。
- `iter` と `into_iter` はキーの昇順で、各キーは 1 回だけ現れる。
- `count_table_dense(values, size)` は長さ `size` の `Vec` を返す。`size` 以上の値があればパニックする。`add` / `remove` に当たる操作は、返された `Vec` に対して `cnt[v] += 1` と書けるので、専用の型は作らない。

疎な表の裏は `BTreeMap` にした。キーの昇順が決まっていて出力が再現でき、ハッシュ衝突を狙った入力にも左右されないためである。`HashMap` 版は作っていない。`Ord` を満たさないキーは、整数や文字列などに直してから渡す。任意の値を配列で数えたい場合は、[座標圧縮](../coordinate-compression/README.md)で値を `0..k` の順位に直してから `count_table_dense` に渡す。

## 計算量

`n` を入力の個数、`d` を異なるキーの種類数とする。キーの比較は定数時間とする。

| 操作 | 疎な表 | 配列 |
|---|---|---|
| 構築 | `O(n log d)` | `O(n + size)` |
| `add`・`remove`・`count` | `O(log d)` | `O(1)`（`Vec` の添字） |
| `total`・`distinct`・`is_empty` | `O(1)` | — |
| `mode`・`iter` の全走査 | `O(d)` | — |
| メモリ | `O(d)` | `O(size)` |

前処理やキャッシュはない。

## 検証

固有操作は [count_table.rs](../../../tests/count_table.rs)、共通操作と固有操作を混ぜた場合は [collection.rs](../../../tests/collection.rs) で検証する。

- 固定ケース: 空入力、1 要素、全部同じ、全部異なる、`add_many(_, 0)`、`remove` の `true` / `false`、回数 0 になったキーが `distinct`・`iter`・`==` から消えること、`mode` の同数、`String` のキーを `&str` で引くこと、`size` 超過のパニック。
- 乱択: 値の範囲が小さい `add` / `add_many` / `remove` の操作列（300 通りのシード）を、`Vec` で持つ愚直な多重集合と各ステップで比較する。配列と疎な表の `count` の一致も確かめる。失敗時には `seed` と `step` が表示される。
- 大きな入力: `n = 500,000` 個の入力で、疎な表（値の範囲 `0..10^9`）と配列（値の範囲 `0..n`）の構築と、疎な表の全要素の `remove` を、それぞれ 5 秒以内に終えることを確認する。時間上限は余裕を持たせた値で、`cargo test` の既定のビルドと `--release` のどちらでも通る。測定環境（4 コア）では、このテスト全体で既定のビルドが約 1.0 秒、`--release` が約 0.4 秒だった。操作回数は数えていない。
- 仕様 Issue の `solve` 案 1〜4（最頻値・アナグラム判定・窓の異なる値の個数・同じ値の組の数）も、このテストで動かしている。

## 提出形の検証

`count_table` は [コレクションの操作別トレイト](../collection/README.md)を実装し、`collection` の列と Map の比較更新は `chmin_chmax` を使う。そのため、固有操作だけを呼ぶ提出例でも `src/count_table.rs` 単独ではコンパイルできない。

[共通の展開処理](../../../tests/support/expand.rs)は、`&["count_table"]` を指定すると不足する依存先を補う。[自作例の set_counts](../../../tests/problems/collection.rs) はこの指定を使い、[公式ケースのテスト](../../../tests/library_checker.rs)は `&["chmin_chmax", "collection", "count_table"]` と明示する。どちらも `collection` の子モジュールを含めて 3 モジュールを 1 回ずつ展開する。

Library Checker に出現回数を数えるだけの問題はないので、窓に要素を足し引きする [Static Range Count Distinct](https://judge.yosupo.jp/problem/static_range_count_distinct)（問題 ID `static_range_count_distinct`）で確認する。同じ問題に、カウントテーブルを使う提出例と座標圧縮を使う提出例の 2 つを置き、どちらも公式ケースで検証する。

| 提出例 | 使うもの | テスト名 |
|---|---|---|
| [`library_checker_static_range_count_distinct_count_table.rs`](../../../examples/library_checker_static_range_count_distinct_count_table.rs) | `count_table()` | `static_range_count_distinct_count_table` |
| [`library_checker_static_range_count_distinct.rs`](../../../examples/library_checker_static_range_count_distinct.rs) | `compress`（[座標圧縮](../coordinate-compression/README.md)） | `static_range_count_distinct` |

どちらも Mo のアルゴリズムで区間 `[l, r)` の異なる値の個数を答える。値は最大 `10^9` なので、値を昇順の順位 `0..k` に直し、窓の回数を長さ `k` の配列で持つ。カウントテーブルの提出例では、`count_table()` が返す表のキー（昇順・重複なし）を順位の表にし、各要素の順位を二分探索で求める。窓を `BTreeMap` の `CountTable` にして Mo のアルゴリズムで解くと、約数億回の `add` / `remove` が `log d` 倍になり、制限（5 秒）に収まらないので使わない。この提出例は `count_table_dense` を使っていない。問題の入力が `0..m` の整数ではないためで、`count_table_dense` は `tests/count_table.rs` と `solve` 案 4 で確認している。

[Library Checker で検証する](../../tools/library-checker.md) の手順で上流を取得し、ケースを生成する。

```
python3 .library-checker/problems/generate.py -p static_range_count_distinct
```

同じ手順の環境変数を指定し、次のテストを実行する。

```
cargo test --test library_checker -- --ignored --exact static_range_count_distinct_count_table
```

テストは doc コメントを省いた単一ファイルを `rustc --edition=2024 -O` でコンパイルし、各公式入力を 10 秒に制限して実行して、公式チェッカーで出力を確認する。
