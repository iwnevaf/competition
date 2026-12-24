# 解答用プロジェクトと提出用の展開

ライブラリのリポジトリとは別のディレクトリで、ライブラリを依存に追加して解答を書き、提出時に単一ファイルへ展開する。

Nim の解答の構成と展開の規則は [Nim の解答と提出](nim-submission.md)に書く。この文書では Rust の解答を扱う。

展開は [`cpt`](cpt.md) の `cpt bundle` で行う。この文書は解答用プロジェクトの構成と展開の規則を扱い、`cpt` のほかのコマンドは [cpt.md](cpt.md) にまとめる。

## 使い方

```text
competition/            このリポジトリ（main を使う）
contest/                解答用プロジェクト（competition の隣に置く）
  Cargo.toml
  rust-toolchain.toml
  src/bin/a.rs
```

```sh
cargo install --path competition/cpt
cpt new a                              # テンプレートを適用する
cd contest
cargo run --bin a                      # 手元で実行する
cpt test a                             # cases/a/ のテストケースで検証する（cpt.md）
cpt bundle a -o submit.rs              # AtCoder 向け（全体展開）
cpt bundle a --codeforces -o submit.rs
```

解答は、展開しないときと同じ書き方をする。

```rust
use competition::*;
use std::io;

fn solve(input: &str) {
    let mut tokens = input.split_ascii_whitespace().map(|t| t.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let q = tokens.next().unwrap();
    let mut uf = UnionFind::new(n);
    // クエリを処理する
}

fn main() -> io::Result<()> {
    solve(&io::read_to_string(io::stdin())?);
    Ok(())
}
```

提出ファイルは次の順に並ぶ。

```rust
// competition: https://github.com/iwnevaf/competition/tree/<コミットハッシュ>
// （解答のファイルをそのまま）
#[allow(dead_code, unused_imports, unused_macros)]
mod competition {
    // （ライブラリ）
}
```

## 解答用プロジェクトの雛形

雛形はこのリポジトリの `cpt/template/` に置き、`cpt new` が `competition` の隣へコピーする。

- `Cargo.toml` は edition 2024 とし、ライブラリを 1 行の `competition = { path = "../competition" }` で参照する。
- `rust-toolchain.toml` は `channel = "1.89.0"` とする（[AtCoder の言語一覧](https://img.atcoder.jp/file/language-update/2025-10/language-list.html)）。エディタが同じ版の rust-analyzer と rustfmt を使い、`cargo clippy` も動くように、`components = ["rust-analyzer", "rustfmt", "clippy"]` も指定する。VS Code の設定は [VS Code の開発環境](vscode.md) を参照。
- `proconio` などの外部クレートは、提出先にある版を指定して利用者が追加する。展開ツールは外部クレートを展開しない。

## テンプレートの適用

`cpt/template/src/bin/a.rs` が解答のテンプレートで、ロジックは `solve` に書く。`cpt new` がこれを解答用プロジェクトの `src/bin/<名前>.rs` にコピーする。

```sh
cpt new a b c     # どのディレクトリで実行してもよい
cpt new -f a      # 既にある解答をテンプレートで置き換える
```

- 適用先は `competition` の隣の `contest/`。環境変数 `CONTEST_DIR` で変えられる（[cpt の共通の規則](cpt.md#構成)）。隣以外に置くときは、雛形の `Cargo.toml` が `path = "../competition"` を指しているので、適用先の `Cargo.toml` の `path` を直す。
- `Cargo.toml`・`rust-toolchain.toml`・`.gitignore` は、適用先にない場合だけ雛形からコピーする。
- 既にある解答は飛ばす。`-f` を付けると上書きする。
- 名前に使えるのは英数字・`_`・`-`（先頭は `-` 以外）。引数がない場合や使えない名前がある場合は、何も作らずに失敗する。
- インタラクティブ問題では、`main` の中を `solve(&mut Scanner::interactive());` に変える。

## コマンドの契約

```text
cpt bundle <NAME | FILE> [--lang <rust|nim>] [-o <OUT>] [--codeforces] [--library <DIR>] [--allow-unpublished]
```

| 引数 | 内容 |
|---|---|
| `<NAME>` | 問題名。解答用プロジェクト（`CONTEST_DIR`、なければライブラリの隣の `contest/`）の `src/bin/<NAME>.rs` を展開する |
| `<FILE>` | 解答のソース。`/` を含むか `.rs`・`.nim` で終わる引数はパスとみなす。`.rs` では、親ディレクトリをたどって最初に見つかる `Cargo.toml` を解答用プロジェクトとする |
| `--lang <rust\|nim>` | 解答の言語。省略時は、解答がある方か、パスの拡張子で決める（[言語の選択](nim-submission.md#言語の選択)） |
| `-o <OUT>` | 出力先。省略時は標準出力 |
| `--codeforces` | 使うモジュールだけに絞る |
| `--library <DIR>` | ライブラリの場所。省略時はツールのインストール元の親ディレクトリ |
| `--allow-unpublished` | 未公開の変更があっても展開する。参照 URL の代わりに、未公開であることをコメントに書き、標準エラー出力でも警告する |

診断と警告は標準エラー出力へ書く。成功時の終了コードは 0 とする。失敗時は終了コード 2 で終了し、出力ファイルを作らず、既存のファイルも変えない。

次の場合は失敗とする。

- 引数の誤り、ファイルや `Cargo.toml` が読めない。
- ライブラリに未コミットの変更（未追跡のファイルを含む）がある、または `HEAD` が `origin/main` に含まれない（`--allow-unpublished` で無効にできる）。判定には手元の追跡ブランチを使い、通信はしない。
- 解答に `mod competition` がある。
- 出力先が解答のファイルと同じ。
- 全体展開した結果がコンパイルできない。コンパイラの出力を表示する。

出力のサイズが上限を超える場合は、警告して出力する。上限は通常が 512 KiB、`--codeforces` が 65535 バイト。

## 展開の規則

- `src/lib.rs` を起点に、`mod x;` と `pub mod x;` をファイルの中身で置き換える。
- `#[cfg(test)]` の付いたテストモジュールと、`///`・`//!` の行を除く。
- `crate::` は `crate::competition::` に、`$crate::` は `$crate::competition::` に置き換える。
- 解答のファイルは変更しない。

展開は行単位のテキスト処理とし、ツールに外部クレートの依存を持たせない。そのためライブラリ側では、`mod` 宣言を 1 行で書き、テストは `#[cfg(test)]` を付けた別ファイルのモジュールに置く。この形に合わないソースは、展開ツールのテストで検知する。

### 解答側の制限

展開するとライブラリがクレートから解答内のモジュールに変わるため、次の書き方は展開できない。コンパイルの確認で失敗になる。

- 解答内の子モジュールからの `use competition::…;`
- `competition::chmin!` のようなパスを付けたマクロ呼び出し（`use competition::*;` の後の `chmin!` は使える）

## モジュールの絞り込み

`--codeforces` では、次の手順で絞る。単位は `src/lib.rs` 直下のモジュールで、子モジュールは親と一緒に扱う。モジュールを外すときは、その再公開（`pub use`）も外す。

1. 全モジュールを入れた状態で、コンパイルできることを確かめる。
2. モジュールを 1 つ外してコンパイルし、通れば外したままにする。
3. 外せるモジュールがなくなるまで 2 を繰り返す。

依存表と名前解析が要らず、モジュールを追加してもツールを直さずに済む。手元の計測では 1 本あたり約 9〜11 秒かかった（全体展開は約 0.5 秒）。AtCoder では全体展開が上限に収まるので、絞り込みは指定した場合だけ行う。

外した結果、同じ名前の別のメソッドに解決されても、コンパイルは通る。提出前に展開後のファイルでサンプルを実行する。

### コンパイルの確認

解答が外部クレートを使えるように、解答用プロジェクトの `target/` の下に確認用のプロジェクトを作って `cargo check` する。

- 解答用プロジェクトの `Cargo.toml` と `Cargo.lock` を引き継ぎ、`competition` の依存だけを外す（残すと `use competition::…` が曖昧になる）。
- ツールチェーンは解答用プロジェクトと同じものを使う。
- ほかの path 依存の相対パスには対応しない。

## 参照 URL と公開

[AtCoder 生成AI対策ルール](https://info.atcoder.jp/entry/llm-rules-ja)に従い、ABC・ARC・AGC で使う版は**コンテスト開始前に push しておく**。ツールはコンテストの開始時刻を知らないので、開始後に取り込んだ版かどうかは利用者が確認する。

## 1 行化

初版には入れない。文字列リテラルやコメントを壊さない字句解析が要るため、65535 バイトを超える解答が出た時点で検討する。

## 既存の展開処理との関係

[`tests/support/expand.rs`](../../tests/support/expand.rs) は変更しない。このツールへの置き換えは、実装後に別の Issue で扱う。

## 検証条件

次をテストする。テストは `cpt/tests/` にある。通常の `cargo test` のほか、時間がかかるものや追加の準備が要るものは `#[ignore]` にしている。

```sh
cargo test                                                    # 通常のテスト
cargo test -p cpt -- --ignored judge_versions  # rustc 1.89.0 で全提出例
cargo test -p cpt -- --ignored template        # 雛形（rustc 1.89.0）
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems \
  cargo test -p cpt -- --ignored library_checker
```

- 展開
  - 全体展開した出力に、`///`・`//!` の行、`#[cfg(test)]`、未展開の `mod x;` が残らない。
  - `examples` の全提出例を全体展開と `--codeforces` の両方で展開し、`rustc 1.89.0`・edition 2024 でコンパイルできる。
  - 全体展開は edition 2021 でもコンパイルできる。
  - `tests/problems` の入力がある例題は、展開後のバイナリの出力が期待出力と一致する。
- 解答の書き方
  - `use competition::*;`、個別の `use`、`use` なしの `competition::` 付きの呼び出し、`chmin!`・`chmax!`、`collection::swap` が使える。
  - 解答の先頭の内側属性（`#![…]`）が保たれる。
  - 外部クレートを使う解答を、両方の方式で展開できる。
  - 解答側の制限に当たる書き方と `mod competition` は失敗する。
- 絞り込み
  - ライブラリを使わない解答では、全モジュールが外れる。
  - `UnionFind` だけの解答では、ほかのモジュールが残らない。
  - 依存のあるモジュール（`SegmentTree` など）を使う解答では、依存先が残る。
  - 同じ入力からは同じ出力になる。
- コマンド
  - 未コミットの変更、未追跡のファイル、`origin/main` にないコミットで失敗し、`--allow-unpublished` で成功する。
  - 失敗時に既存の出力ファイルが変わらない。
  - 問題名とパスのどちらで指定しても同じ出力になる。`a.rs`・`./a.rs` はパスとして扱う。存在しない問題名・使えない名前は失敗する。
  - 上限の前後で警告の有無が変わる。
- 雛形
  - 雛形をコピーした直後に、ビルドと展開（問題名での指定を含む）ができる。
- Library Checker: [`unionfind`](https://judge.yosupo.jp/problem/unionfind)・[`point_add_range_sum`](https://judge.yosupo.jp/problem/point_add_range_sum)・[`shortest_path`](https://judge.yosupo.jp/problem/shortest_path) の提出例を両方の方式で展開し、公式ケースで検証する。
- 手動（実装 PR に結果を書く）: AtCoder のコードテストで全体展開の出力を、Codeforces の Custom Test で `--codeforces` の出力を実行する。

## 未確認の点

- AtCoder の言語一覧には edition の記載がない。
- Codeforces のソース上限（65535 バイト）は、公式ページで確認できていない。

Codeforces の Custom Test の言語は `Rust 1.89.0 (2024)` である（2026-12-20 に確認）。
