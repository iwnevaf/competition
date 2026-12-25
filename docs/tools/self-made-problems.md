# 自作の例題で検証する

Library Checker に対応する問題がない場合や、代表的な使い方が Library Checker の問題だけでは確かめられない場合は、例題を自作し、提出形のコードがサンプルで正しく動くことを確かめる。0-1 BFS のように Library Checker に問題がなくても、代表的な使い方には例題を作る。乱択・実行時間の検証は AGENTS.md §4 の方針に従い、下の「実装 PR で作るもの」の形で行う。

自作の例題は、AGENTS.md §2 のヘルパーの判断に使う「代表的な例題」を兼ねてよい。AtCoder などの問題を着想元にした場合は、問題文やサンプルを写さず、URL か問題 ID で参照する。

## 仕様 PR で書くこと

例題ごとに `docs/examples/<問題 ID>.md` を作り、次を書く。問題 ID は `<モジュールの短い名前>_<内容>` とする（例: `bfs_distance`）。

- **問題:** 何を求めるかを 1〜2 文で、自分の言葉で書く。
- **入力・出力:** 書式。グラフの例題では頂点を 0 始まりにしてよい。1 始まりの入力の補正を確かめたいときは、そのための例題を作る。
- **制約:** 入力の値の範囲。実行時間を検証する例題では、その上限を含める。
- **答えが複数ある場合:** 出力をそのまま比べるか、チェッカーで確かめるかを書く。チェッカーで確かめる場合は、満たすべき条件を書く。
- **サンプル:** 入力と期待出力の組。各サンプルが何の境界を確かめるかを添える。期待出力は手計算か、ライブラリと独立に書いた愚直解で求める。
- **考え方:** 使うモジュールと、解法の要点、計算量。
- **提出例の `solve`:** Rust と Nim のそれぞれについて、擬似 `solve` の形で書く。

サンプルは「確かめたい境界ごとに 1 つ」を目安に多めに用意する。入れるか迷ったケースは入れる。仕様 PR では、文書に次の行をそのまま書き、サンプルとコードを直接載せる。実装 PR でファイルを置いた後は、[例題の文書](#例題の文書)の形に直し、ファイルを正とする。

```markdown
> **未実装**
```

## 例題の文書

[`segment_tree_range_min`](../examples/segment_tree_range_min.md) を手本にする。節は「問題文（Library Checker では問題の要約）・考え方・実装例・サンプル」の順に置く。サンプルは数が多いことがあるので、最後に置く。問題文の中は「入力・出力・制約」の順に、`###` の見出しで分ける。解法が複数あるときは、「実装例」の代わりに、解法ごとの節を並べる。

使うモジュールの文書からは、そのモジュールの操作が主題になる例題へ、表でリンクする。グラフの構築や入力の読み取りのように補助として使うだけのものは、主題になるモジュールの文書へのリンクにまとめてよい。

サンプルとコードは、ファイルへのリンクだけを書いた行の直後にコードブロックを置いて、ファイルの全体を載せる。

````markdown
[`examples/segment_tree_range_min.rs`](../../examples/segment_tree_range_min.rs)

```rust
```
````

コードブロックの中身は手で書かず、次のコマンドで埋める。ファイルを変えたときも同じコマンドで更新する。

```bash
UPDATE_DOCS=1 cargo test --test example_docs
```

[テスト](../../tests/example_docs.rs)は、環境変数を付けずに実行すると、文書がファイルと一致することと、すべての提出例とサンプルが文書に載っていることを確かめる。改行が CRLF のサンプルは、文書では LF と区別できないので、コードブロックに載せず、文中のリンクで示す。リンクのないコードブロックは、入力の形式などを書く `text` のもの（サンプルの節を除く）と、上の「未実装」の行がある文書でだけ許す。同じ名前の提出例ができた後もこの行が残っていれば、テストは失敗する。

テストは、`docs/modules/` と `docs/examples/` の数式も調べる。GitHub では、全角の句読点や括弧の直後に `$` を書くと数式にならないので、`$` の前に半角空白を入れる。

## 実装 PR で作るもの

- **提出例:** `examples/<問題 ID>.rs` と `nim/examples/<問題 ID>.nim`。どちらも、`cpt` のテンプレートと同じく [`Scanner`](../modules/scanner/README.md) を受け取る `solve` に解法を書く。Rust 版は `fn solve(sc: &mut Scanner)` と `fn main()` を持つ。答えは、`solve` から返して `main` で出力しても、`solve` の中で出力してもよい。
- **サンプル:** `tests/problems/<問題 ID>/<名前>.in` と `.out`。仕様で決めたサンプルをすべて置き、名前は確かめる内容（`unreachable` など）にする。`tests/` の下のサブディレクトリは、`main.rs` がなければテストとして扱われないので、データ置き場に使える。
- **テスト:** `tests/problems.rs` などに置き、通常の `cargo test` で実行する（外部データが要らないので `#[ignore]` を付けない）。次を確かめる。
  1. 提出例を展開して 1 回だけコンパイルする。展開は [`tests/library_checker.rs`](../../tests/library_checker.rs) と同じく、依存する `src/*.rs` を連結してその `///` 行と `use crate::` 行を省き、提出例の `use competition::…;` 行を省く。
  2. すべてのサンプルで、出力が期待出力と一致する（またはチェッカーを通る）。比較は空白区切りのトークン列で行い、末尾の改行や空白の違いは無視する。チェッカーはテスト内の関数（例: `fn check(input: &str, output: &str) -> Result<(), String>`）として書く。
  3. 乱択の小さな入力で、テスト内に書いた愚直解と一致する（またはチェッカーを通る）。入力ごとに 1. のバイナリを起動して比べる。シードを固定し、失敗した入力を出力する。
  4. 大きな入力を扱う例題では、制約上限の入力が指定した時間内に終わる。上限の入力はテスト内で生成し、大きな `.in`・`.out` はコミットしない。時間上限は既存のテスト（`tests/graph.rs` など）と同じく、release ビルドの値と debug ビルドの緩い値を分ける。入力条件・時間上限・ビルド設定・実行環境を記録する。

既存の [`examples/graph_bfs.rs`](../../examples/graph_bfs.rs) のように、提出例のファイル内に `#[test]` で `solve` を確かめる書き方もある。ただしこれは `cargo test --example <名前>` で実行し、通常の `cargo test` では走らない。また、ライブラリを `use competition::…` で使うので、展開した提出形のコンパイルは確かめられない。自作の例題の検証には上のテストを使う。

## 提出形のテストを追加する

[共通処理](../../tests/problems.rs)と [BFS の例](../../tests/problems/bfs.rs)を参照する。検証には Rust 2024 edition に対応する Cargo と rustc を使う。

1. `examples/<問題 ID>.rs` と `tests/problems/<問題 ID>/` のサンプルを用意する。既存の問題のサンプルを増やすときは、`.in`・`.out` の組と、文書の対応する箇所を追加すればよい。
2. 問題ごとのテストは `tests/problems/<分野>.rs` に置く。新しいファイルは `tests/problems.rs` から `#[path = "problems/<分野>.rs"] mod <分野>;` で読み込む。問題 ID をテストの関数名にする。
3. テストの最初に `Submission::compile(id, modules)` を 1 回呼ぶ。`modules` は使う `src` のファイル名から `.rs` を除いた列。

   [展開処理](../../tests/support/expand.rs)は、次の依存先が省かれていれば自動で補う。表にない依存先は `modules` に含める。

   | 指定 | 補う依存先 |
   |---|---|
   | `grid` | `graph` |
   | `trial_division` | `prime_sieve`・`integer` |
   | `integer` | `algebra` |
   | `count_table` | `collection`（[回数表の提出形](../modules/count-table/internals.md#検証の方法と結果)） |
   | `collection` | `chmin_chmax` |
   | `algebra` | `prime_field`・`binary_power`・`monoid` |
   | `prefix_sums` | `index_or_minus_one`・`algebra`・`collection` |

   展開時には各ファイルを同名のモジュールで囲み、`collection`・`grid` は `pub mod` にして `src/lib.rs` の `pub use` で指定した項目だけを、他のモジュールからは公開項目すべてを再エクスポートする。これで複数のファイルが同じ名前を `use` しても衝突しない。取り除く `use crate::` と `use competition::` は 1 行で書く。
4. `submission.samples(id, check)` はディレクトリ内の全 `.in` を実行し、対応する `.out` とトークン列を比較してから `check(input, output)` を呼ぶ。追加の検査が不要なら `|_, _| {}` を渡す。乱択と上限の入力には `submission.run(input, limit)` を使い、返された文字列を愚直解やチェッカーで検査する。時間制限の型は `Duration`。

`cargo test --test problems` で全問、`cargo test --release --test problems bfs_shortest_path -- --nocapture` で指定した問題の実行時間を確認できる。展開したソースとバイナリは Cargo のテスト用一時ディレクトリ（`CARGO_TARGET_TMPDIR`）の問題 ID ごとのディレクトリに置く。提出形のコンパイルはどちらも `rustc --edition=2024 -O` で行う。

## Nim 版の提出例を検証する

Nim の提出例は `nim/examples/<問題 ID>.nim` に置き、サンプルは Rust 版と共用する。次のコマンドはどれも、末尾に問題 ID を並べると対象を絞れる。

```bash
nim r --hints:off nim/tests/submission.nim     # 展開・コンパイルし、サンプルで確かめる
nim r --hints:off nim/tests/compare_rust.nim   # 同じ乱択入力で、Rust 版の提出例と出力を比べる
nim r --hints:off nim/tests/compare_rust.nim large   # 大きな入力を 1 件ずつ与え、CPU 時間も比べる
```

`compare_rust.nim` には、問題ごとに入力の生成器を書く。生成器のない提出例があれば失敗する。最短路や直径の経路のように、答えが一意でなく契約でも選び方を定めていない出力は、`mode = firstValue` で先頭の値だけを比べる。インタラクティブ問題 `scanner_guess_number` は対象にせず、`submission.nim` がジャッジを務めて確かめる。
