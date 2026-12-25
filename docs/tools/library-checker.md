# Library Checker で検証する

導入確認には [A + B](https://judge.yosupo.jp/problem/aplusb)（問題 ID `aplusb`）を使う。提出ファイルは [`examples/library_checker_aplusb.rs`](../../examples/library_checker_aplusb.rs) に置く。

## 必要なツール

Git、Rust 2024 edition に対応する `cargo` と `rustc`、Python 3.8 以降、C++17 に対応し `__int128_t` が使える `g++` または `clang++` が必要。次の手順は Linux で確認した。Windows では未確認で、上流の README は MinGW-w64 の利用を挙げている。上流の生成ツールについては [Library Checker Problems の README](https://github.com/yosupo06/library-checker-problems/blob/6a94d97d96c5857de0c4b2a96ff85b49062ce9d3/README.md) を参照する。

## 公式ケースを生成する

リポジトリのルートで実行する。確認に使った上流コミットを `.library-checker/problems`（Git の管理対象外）に取得し、`aplusb` の入力、期待出力、公式チェッカーを生成する。Windows では `python3` を `python` に読み替える。Python の `colorlog` は色付きログ用で、未導入でもケースを生成できる。

```
git init --quiet .library-checker/problems
git -C .library-checker/problems fetch --depth=1 https://github.com/yosupo06/library-checker-problems.git 6a94d97d96c5857de0c4b2a96ff85b49062ce9d3
git -C .library-checker/problems checkout --quiet --detach FETCH_HEAD
python3 .library-checker/problems/generate.py -p aplusb
```

## 提出形をコンパイルして検証する

環境変数 `LIBRARY_CHECKER_PROBLEMS` に上流の場所を指定し、テスト名に問題 ID を指定する。

Bash の場合:

```bash
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --test library_checker -- --ignored --exact aplusb
```

PowerShell の場合:

```powershell
$env:LIBRARY_CHECKER_PROBLEMS = ".library-checker/problems"
cargo test --test library_checker -- --ignored --exact aplusb
```

[テスト](../../tests/library_checker.rs)は、どの提出例にも [`scanner`](../modules/scanner/README.md) を合わせて展開し、`rustc --edition=2024 -O` で単体コンパイルし、各入力を 10 秒に制限して実行し、実出力を公式チェッカーに渡す。失敗時は問題 ID と、ケースの実行や判定に失敗した場合はケース名を表示する。成功時の件数は、末尾に `--nocapture` を追加すると表示される。入力は `.library-checker/problems/sample/aplusb/in/` にある。

公式ケースが必要なテストは `#[ignore]` を付けているため、通常の `cargo test` では実行しない。

## Pow of Matrix を検証する

[Pow of Matrix](https://judge.yosupo.jp/problem/pow_of_matrix)（問題 ID `pow_of_matrix`）では [提出例](../../examples/library_checker_pow_of_matrix.rs) と `monoid.rs`・`binary_power.rs` を用いる。展開時に doc コメントと `use crate::` の行を省き、単体コンパイルした提出コードを1ケース5秒以内で実行する。

```bash
python3 .library-checker/problems/generate.py -p pow_of_matrix
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --test library_checker -- --ignored --exact pow_of_matrix --nocapture
```

## Matrix Product を検証する

[Matrix Product](https://judge.yosupo.jp/problem/matrix_product)（問題 ID `matrix_product`）では [提出例](../../examples/library_checker_matrix_product.rs) と `monoid.rs`・`binary_power.rs`・`prime_field.rs` を用いる。展開時に doc コメントと `use crate::` の行を省き、単体コンパイルした提出コードを 1 ケース 10 秒以内で実行する。

```bash
python3 .library-checker/problems/generate.py -p matrix_product
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --test library_checker -- --ignored --exact matrix_product --nocapture
```

2026-12-14 に Linux（22 スレッド）、rustc 1.99.1、`rustc --edition=2024 -O` で 22 ケースすべてが成功した。上限の `N = M = K = 1024` の 3 ケース（`max_random_00`〜`02`）は、負荷の低い状態で 3 回ずつ測って各 1.1〜1.3 秒、最大メモリは約 35 MB だった。時間制限は公式と同じ 10 秒。

## Tree Diameter を検証する

[Tree Diameter](https://judge.yosupo.jp/problem/tree_diameter)（問題 ID `tree_diameter`）では [提出例](../../examples/library_checker_tree_diameter.rs) と `graph.rs`・`depth_first_search.rs` を展開し、公式チェッカーで直径の長さと経路を検証する。最遠頂点が複数ある場合はどの直径を出してもよい。制限は 1 ケース 5 秒。

上流の解答例は再帰を使い、50 万頂点のパス `line_00` の生成でスタックを使い切る場合がある。Linux の Bash では、次のように生成用のサブシェルだけスタック上限を広げる。提出形は反復 DFS を使うため、通常のスタック上限で実行できる。

```bash
(ulimit -s unlimited && python3 .library-checker/problems/generate.py -p tree_diameter)
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact tree_diameter --nocapture
```

## Shortest Path を検証する

[Shortest Path](https://judge.yosupo.jp/problem/shortest_path)（問題 ID `shortest_path`）では [提出例](../../examples/library_checker_shortest_path.rs) に `graph`・`dijkstra` と `Zero` の依存先を含めて展開する。公式チェッカーが距離と経路を検査する。制限は 1 ケース 5 秒。

```bash
python3 .library-checker/problems/generate.py -p shortest_path
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact shortest_path --nocapture
```

## SegmentTree と FenwickTree を検証する

[Point Add Range Sum](https://judge.yosupo.jp/problem/point_add_range_sum)（`point_add_range_sum`、[提出例](../../examples/library_checker_point_add_range_sum.rs)）と [Point Set Range Composite](https://judge.yosupo.jp/problem/point_set_range_composite)（`point_set_range_composite`、[提出例](../../examples/library_checker_point_set_range_composite.rs)）で [`SegmentTree`](../modules/segment-tree/README.md) を確かめる。`point_add_range_sum` は [`FenwickTree`](../modules/fenwick-tree/README.md) の[提出例](../../examples/library_checker_point_add_range_sum_fenwick.rs)も同じテストで検証する。展開時の依存先は共通の展開処理が補う。制限は 1 ケース 5 秒。

```bash
python3 .library-checker/problems/generate.py -p point_add_range_sum point_set_range_composite
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact point_add_range_sum point_set_range_composite --nocapture
```

## Static Range Count Distinct を検証する

[Static Range Count Distinct](https://judge.yosupo.jp/problem/static_range_count_distinct) の[回数表を使う提出例](../modules/count-table/internals.md#検証の方法と結果)では、`chmin_chmax`・`collection`・`count_table` を展開する。`count_table` だけを指定した場合も、[共通の展開処理](../../tests/support/expand.rs)が残りの 2 モジュールを補う。次のコマンドで座標圧縮を使う提出例も一緒に検証できる。

```bash
python3 .library-checker/problems/generate.py -p static_range_count_distinct
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored static_range_count_distinct --nocapture
```

## Associative Array を検証する

[Associative Array](https://judge.yosupo.jp/problem/associative_array)（問題 ID `associative_array`）では [提出例](../../examples/library_checker_associative_array.rs) に `chmin_chmax` と `collection` を展開する。`Table` を `HashMap` と `BTreeMap` に切り替え、同じ代入・照会を両方で検証する。制限は 1 ケース 5 秒。[計測結果](../modules/collection/internals.md#提出形の計測結果)も参照。

```bash
python3 .library-checker/problems/generate.py -p associative_array
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact associative_array --nocapture
```

## Static Range Sum を検証する

[Static Range Sum](https://judge.yosupo.jp/problem/static_range_sum) は [累積和の検証手順](../modules/prefix-sums/internals.md#検証の方法と結果)で、既存の `prefix_sums` と `PrefixSums::from_unsigned` の両方を確認する。どちらも共通の展開処理で `prefix_sums` と依存先を連結し、1 ケース 5 秒以内で実行する。

## Enumerate Primes を検証する

[Enumerate Primes](https://judge.yosupo.jp/problem/enumerate_primes)（問題 ID `enumerate_primes`）では [提出例](../../examples/library_checker_enumerate_primes.rs) に `prime_sieve` を展開し、[`primes_up_to`](../modules/prime-factorization/README.md) を検証する。制限は 1 ケース 10 秒。

```bash
python3 .library-checker/problems/generate.py -p enumerate_primes
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact enumerate_primes --nocapture
```

## Many A + B を検証する

[Many A + B](https://judge.yosupo.jp/problem/many_aplusb)（問題 ID `many_aplusb`）と [Many A + B (128 bit)](https://judge.yosupo.jp/problem/many_aplusb_128bit)（問題 ID `many_aplusb_128bit`）では、[提出例](../../examples/library_checker_many_aplusb.rs)と [128 bit の提出例](../../examples/library_checker_many_aplusb_128bit.rs)に `scanner` を展開し、[`Scanner`](../modules/scanner/README.md) の読み取りの速さと `i128` の読み取りを検証する。制限は 1 ケース 5 秒。

```bash
python3 .library-checker/problems/generate.py -p many_aplusb many_aplusb_128bit
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --test library_checker -- --ignored --exact many_aplusb --nocapture
```

## Nim 版を検証する

[Nim の提出例](../../nim/examples)は、[`nim/tests/library_checker.nim`](../../nim/tests/library_checker.nim) が展開して `nim cpp` でコンパイルし、Rust 版と同じ時間制限と公式チェッカーで確かめる。`unionfind` の制限は 5 秒とした。引数で問題 ID を絞れる。省略すると、提出例がある全問題を実行する。

```bash
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim aplusb many_aplusb
```
