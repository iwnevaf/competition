# Fenwick 木の内部

[`FenwickTree`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

| 条件 | 実装するトレイト | 備考 |
|---|---|---|
| `M: Commutative` | `CollectionTypes`（`Key = usize`、`Value = M::Value`）・`LenExt`・`IsEmptyExt`・`HasKeyExt`・`LookupExt`・`EntriesExt`（`KeyRef = usize`） | |
| `M: Commutative + Group` | `SetExt`・`SwapExt`・`FoldExt` | |
| `M = Additive<T>` | `AddAtExt` | `a[i] ← a[i] + delta` |
| `M = Min<T>` | `ChminAtExt` | 現在値より小さいときだけ置き換えて `true` |
| `M = Max<T>` | `ChmaxAtExt` | 現在値より大きいときだけ置き換えて `true` |

トレイトと同名の固有メソッドは実装を共有する。`add_at`・`chmin_at`・`chmax_at` と `lookup`・`has_key`・`entries` はトレイトを `use` して呼ぶ。`add_at` を `Additive<T>` に限る理由は [`SegmentTree`](../segment-tree/internals.md#add_at-を加法に限る理由) と同じ。任意の可換モノイドの更新には `op_at` を使う。

`IndexMut`・可変スライス・`Deref` は実装しない。

構築をイテレータのメソッドとして書くための `FenwickTreeExt` は、すべての `Iterator` に実装する。`M` と `M::Value` がともに `Clone`（`Debug`）なら、木も `Clone`（`Debug`）になる。

## Nim での対応

トレイトの代わりに、同名の手続きを多重定義する。`FenwickTree::new` は `fenwickTree`、`with_len` は `initFenwickTree`、`as_slice` は `values` に当たる。`isCommutative(M)` が真でない演算での構築と、`inv` のない演算での `set`・`swap`・`fold` は、コンパイルエラーになる。

## 正しさと計算量

1 始まりの節点 `k` は、末尾が `k` で長さが `k` の最下位ビット（`k & k.wrapping_neg()`）の区間の値を持つ。接頭辞 `[0, r)` は、このような区間を高々 `h` 個合わせたものになる。一点の更新は、その点を含む節点だけに値を演算する。可換なので、後から加えた値を区間の末尾に演算しても結果は変わらない。

- **区間:** `fold(l..r)` は `m.op(&m.inv(&P_l), &P_r)`。`P_k` は先頭 `k` 個の値。
- **代入:** `set(i, x)` は各節点に差分 `inv(v_i) · x` を演算し、元の値を `x` にする。
- **`Min`・`Max`:** 値が小さく（大きく）なるときだけ更新するので、節点には新しい値を演算するだけでよい。任意の代入はできない。

$h$ を $n$ の 2 進表記の桁数（`n = 0` なら 0）とする。

| 操作 | `op` の回数の上限 | `inv` | 時間 |
|---|---|---|---|
| `new`・`with_len` | `2n` | 0 | O(n) |
| `op_at`・`add_at`・`set` | `h + 1` | `set` は 1 | O(log(n + 2)) |
| `chmin_at`・`chmax_at` | `h` | 0 | O(log(n + 2)) |
| `swap` | `2h + 2` | 2 | O(log(n + 2)) |
| `prefix_fold` | `h` | 0 | O(log(n + 2)) |
| `fold` | `2h + 1` | 1 | O(log(n + 2)) |
| `a[i]`・`lookup`・`as_slice`・`len` | 0 | 0 | O(1) |

時間は単位元の生成・演算・値の扱いを定数時間とした場合。元の値 `n` 個と節点の値 `n` 個を保持する。元の値を持つのは、`a[i]` を O(1) にして `SegmentTree` や `Vec` と差し替えやすくし、`set`・`chmax_at` で現在値をすぐ使えるようにするため。

## 設計の判断

- **`SegmentTree` との違い:** `set`・`swap`・`fold` に逆元が要る。接頭辞の照会 `prefix_fold` は、逆元がなくても使えるように `fold` と分けた。全体の集約は $O(\log n)$ で、`fold_all` は用意しない。
- **`FoldExt` の実装は可換群に限る:** `FoldExt` は任意の区間に答える必要がある。接頭辞用のトレイトは、実装する構造が 1 つだけなので作らない。
- **構築の書き方:** `FenwickTree::new` に加えて自由関数とイテレータのメソッドを置く理由は、[`SegmentTree` と同じ](../segment-tree/internals.md#構築の書き方を複数用意する理由)である。`Additive::new()` を省く短縮形や、`PrefixSums` の `from_unsigned` に当たるヘルパーは、同じ書き方が繰り返される提出例がまだないので追加しない。
- **累積値の二分探索**（ $k$ 番目の要素を探すなど）は対象外とする。

## 検証条件

以下は Rust 版について書く。Nim 版でも、`usize::MAX`・`Clone`・トレイト・展開に関わるものを除いて同じ条件を確かめる。

- **固定ケースの長さ:** 0、1、2、3、4、5、7、8、9。2 のべきとその前後を含める。
- **愚直解との比較:** 固定例と乱択（長さ 0〜20、シード固定、失敗時にシードと操作列を出力）で、各更新の後に全要素・全接頭辞（群なら全区間も）を `Vec` と比べる。`Additive<i64>`（負の加算を含む）、`Additive<usize>`、`Min`、`Max`、`Group` を持たない自作の可換モノイド（GCD など）を使う。
- **`FoldExt` の契約テスト:** [`fold` の検査関数](../fold/internals.md#検証条件)を `Additive<i64>` と `Additive<Fp<998244353>>` に適用する。更新を挟んだ後にも適用する。非可換な演算は型境界で渡せないので、この構造には適用しない。
- **空の列:** `len() == 0`、`prefix_fold(0)` が単位元、群では `fold(..)` も単位元、`a[0]` と更新がパニック、`lookup(&0)` が `None`。
- **境界:** 両端、同じ添字の反復更新、`i == n`、`r == n + 1`、`usize::MAX` のパニック。パニック後も内容が変わらないこと。
- **型:** `Clone` のない値で構築・`op_at`・`set`・`swap`・`prefix_fold`・`fold` ができる。非可換な演算を渡すこと、逆元のないモノイドで `set`・`fold` を呼ぶこと、`a[i] = x` と `a[i] += x` が `compile_fail` になる（通る通常例と対にする）。
- **構築と差し替え:** `new`・`fenwick_tree`・`.fenwick_tree(m)` が同じ結果になる。同じトレイト境界の関数に `SegmentTree` と `FenwickTree` を渡して結果が一致する。
- **演算の回数:** 呼び出しを数える演算で、[表の上限](#正しさと計算量)を超えないことを確かめる。
- **展開の依存先:** `fenwick_tree` を指定した提出形が単体でコンパイルできるように、依存先（`collection`・`chmin_chmax`・`algebra`・`monoid`・`prime_field` など）を[展開処理](../../../tests/support/expand.rs)が補うか、テストの指定に明示する。
- **提出形:** `point_add_range_sum` の全公式ケース、自作 3 問の全サンプルと愚直解との乱択比較。上限の入力（ $N = Q = 5 \times 10^5$、転倒数と部分列は $N = 5 \times 10^5$）を release ビルドで 1 ケース 5 秒以内（debug の停止検知は 15 秒）。`rustc --edition=2024 -O` でコンパイルし、入力条件・ビルド設定・実行環境・実測値を記録する。

## 検証の方法と結果

```bash
# Rust
cargo test --test fenwick_tree
cargo test --release --test problems fenwick_tree
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact point_add_range_sum

# Nim
nim r --hints:off nim/tests/run.nim test_fenwick_tree
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim point_add_range_sum
```

Nim 版では、`PrefixSums`・`SegmentTree`・`FenwickTree` の提出例全体の CPU 時間は Rust 版の 1.3〜2.2 倍で、差の大半は入出力だった（2026-12-23、Linux、GCC 15、`-d:release`、他の処理と並行）。以下は Rust 版の結果である。

提出形の時間は、入力の読み取りを `Scanner` に書き換える前（[#160](https://github.com/iwnevaf/competition/issues/160)）の値である。

環境は Ubuntu 26.04.1 LTS、Intel Core Ultra 7 155H（22 スレッド）、メモリ 30 GiB、rustc 1.99.1。提出形はすべて `rustc --edition=2024 -O` でコンパイルし、ケースを直列に実行した。表は起動から終了の確認（約 5 ms 間隔）までの経過時間。

| 対象 | 入力の上限 | 上限時間 | 最長の実測値 |
|---|---|---|---:|
| `point_add_range_sum`（公式 21 ケース） | N, Q = 500,000 | 5 秒 | 127 ms |
| `fenwick_inversion`（生成した上限ケース） | N = 500,000 | release 5 秒、debug 15 秒 | 86 ms |
| `fenwick_point_updates`（生成した上限ケース） | N, Q = 500,000 | release 5 秒、debug 15 秒 | 51 ms |
| `fenwick_max_increasing_sum`（生成した上限ケース） | N = 500,000 | release 5 秒、debug 15 秒 | 102 ms |
