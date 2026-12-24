# Nim の解答と提出

Rust 製の [`cpt`](../cpt.md) を拡張し、`new`・`add`・`test`・`bundle` を Nim の解答にも使えるようにする。ここに書いていない挙動は [cpt.md](../cpt.md) と [bundle.md](../bundle.md) に従う。

## 構成

```text
contest/
  src/bin/a.rs     Rust の解答
  nim/a.nim        Nim の解答
  nim/nim.cfg      ライブラリの場所とコンパイル設定
  cases/a/1.in     テストケース（言語によらず共通）
```

テンプレートは次の形にする。

```nim
import competition

proc solve(sc: Scanner) =
  discard

solve(initScanner(stdin.readAll))
```

`solve` の外に変数を置くとグローバル変数になり遅くなるので、処理は `solve` に書く。

`cpt new --lang nim a` は、`nim/a.nim` を作り、`nim/nim.cfg` と `.gitignore` をない場合だけ置く。`Cargo.toml` と `rust-toolchain.toml` は置かない。

`nim.cfg` には、ライブラリの場所・実行ファイルの置き場・`multimethods:on`・抑える警告を書く。`-d:release` はコマンドで指定する。`--opt:speed` は `-d:release` に含まれるので書かない。ライブラリは、解答用プロジェクトの隣の `competition/` にあれば `$config/../../competition/nim/src`（`$config` は `nim.cfg` のあるディレクトリ）、それ以外の場所なら `cpt` のインストール元の絶対パスで指す（パスの `$` は `$$` と書く）。ライブラリを動かしたときは `path` の行を直す。`nim cpp -d:release -r nim/a.nim` のように直接コンパイルした場合の実行ファイルは、`outdir` の設定により `target/nim/` にできる。

Nim はファイル名をモジュール名とみなすので、Nim の解答に使える問題名は、英字で始まり、英数字と `_` だけからなり、`_` が連続しないものに限る。`a_` のように末尾が `_` の名前と、`type` のような予約語は、Nim 2.2.4 でコンパイルできるので使える。`competition` は、大文字小文字の違うものも含めて、ライブラリと重なるので使えない。それ以外の名前（`1`、`a-b` など）は、何も作らずに終了コード 2 で失敗する。

実行ファイルと `nimcache` は `target/cpt/<NAME>/` に置き、解答の隣には何も作らない。中は次のように分ける。

```text
target/cpt/a/
  nim-release/    cpt test
  nim-debug/      cpt test --debug
  nim-bundled/    cpt test --bundled と cpt bundle
  submit.nim      展開したコード
```

解答用プロジェクトの外にある Nim のファイルを `cpt bundle` に渡した場合は、一時ディレクトリでコンパイルを確かめ、終わったら消す。コンパイルに失敗した場合も同じである。

## 言語の選択

`--lang <rust|nim>` を全サブコマンドに加える。

- `cpt new` の既定は `rust` とする。
- `test`・`add`・`bundle` で省略した場合は、解答がある方の言語を使う。両方にあれば、`add` はそのまま保存し、`test` と `bundle` は `--lang` を求めて失敗する（終了コード 2）。どちらにもなければ、いずれのサブコマンドも終了コード 2 で失敗する。
- `cpt bundle` では、`/` を含むか、`.rs` か `.nim` で終わる引数をパスとみなす。言語は拡張子で決め（`.nim` なら Nim、それ以外は Rust）、`--lang` と食い違えば失敗する。
- Nim のファイルを直接指定した場合は、そのファイルがあるディレクトリの `nim.cfg` を使ってコンパイルを確認する。`Cargo.toml` は探さない。

`cpt test` は[規約のコマンド](conventions.md#コンパイル条件)でコンパイルする。`--debug` では `-d:release` を外す。`--codeforces` は、`cpt bundle` を含めて Nim の解答では失敗とする。

## 展開の規則

1. 解答の `import competition` だけの行を、依存の順に並べたライブラリの中身で置き換える。先頭に参照 URL のコメントを置く。
2. 各モジュールから、行頭の空白を除いて `##` で始まる行と、ライブラリ内のモジュールを指す `import`・`export` を除く。
3. 標準ライブラリの `import` は残す。
4. 展開した結果を規約のコマンドでコンパイルできることを確かめる。

順序は `nim/src/competition.nim` の `import` の順とし、`cpt` は並べ替えない。`import competition` の行がない解答には、ライブラリを入れない。

コンパイルの確認では、展開したコードを標準入力から渡し、解答のあるディレクトリで `nim` を実行する。解答の隣にファイルを作らずに、そこの `nim.cfg` を使うためである。エラーの場所は、展開する前の解答かライブラリのファイル名と行番号に直して表示する。解答の先頭の BOM は除く。

手元のコンパイルでは、提出先にないファイルも使えてしまう。そこで、`-d:nimBetterRun` で残る依存の記録を調べ、次のどれでもないファイルを使っていれば失敗とする。場所は問わず、`staticRead` で読んだファイルと `{.compile.}` で加えた C のソースも含む。

- Nim 本体（`system.nim` のあるディレクトリと、それが `lib/` なら隣の `compiler/`・`dist/`）
- nimble のパッケージ（`.nimble`・`nimble`・`nimbledeps` の直下の `pkgs`・`pkgs2`）
- 設定ファイル（`nim.cfg`・`config.nims`）

記録の形が想定と違うか、`system.nim` が見つからない場合も失敗とする。

nimble のパッケージは、提出先に入っているものがあるので通す。使うものが提出先にあるかは利用者が確かめる。`staticExec` のコマンドが読むファイル、C のヘッダー、リンクするライブラリは記録に残らないので、検査できない。

参照 URL と未公開の変更の扱いは Rust 版と同じで、`nim/` を含むリポジトリ全体を調べる。

Rust 版と同じく行単位のテキスト処理とする。展開すると全モジュールが 1 つのモジュールになるため、ライブラリ側は次を守る。

- 公開しない名前も、全モジュールを通して重複させない。最上位の公開しない名前は `competition`（型は `Competition`）で始め、解答の名前と衝突しないようにする。どちらも `submission.nim` が検査する。
- 文書は `##` で始まる行だけに書く。コードの後ろに続ける `##` と、`##[ … ]##` は使わない。
- `import` と `export` は 1 行に 1 文で書く。
- 複数行の文字列リテラルに、`##`・`import`・`export` で始まる行を書かない。

### 解答側の制限

次の書き方は展開できない。初めの 2 つは展開時に、残りはコンパイルの確認で失敗になる。

- `import competition` を、行頭から単独の行に書かない（`import competition/algebra`、同じ行の後ろにコメントや `;` を続けたもの、`import competition, std/strutils`、`from competition import …`、`import competition except …`）。
- `import competition` を 2 回以上書く。
- `competition.gcd` のように、モジュール名で修飾する。
- ライブラリと同じ引数の手続きや、同じ名前の型を定義する。引数の名前まで同じ手続きは定義で、名前だけが違う手続きは呼び出しで失敗する。
- ライブラリの公開名と同じ名前の定数・変数を最上位に置く（`const modulus` は `Mint.modulus` と衝突する）。`limit`・`count`・`rank`・`height`・`width` なども公開名である。展開しない `cpt test` では通るので、定数も `solve` の中に置くか、`cpt test --bundled` で確かめる。`solve` の中のローカル変数は衝突しない。
- 自作の別のファイルを `import`・`include`・`staticRead`・`{.compile.}` で使う。

## 検証条件

テストは `cpt/tests/nim.rs` と `cpt/src/nim/tests.rs` にある。Nim が要らないものは通常の `cargo test` に含まれる。Nim が要るものは `#[ignore]` にしているので、`nim` 2.2.4 を PATH に入れて次のように実行する。

```sh
cargo test -p cpt --test nim -- --ignored
```

- 全提出例を展開してコンパイルし、サンプルの出力が期待出力と一致する。
- 全モジュールを連結した状態でコンパイルできる（非公開の名前が重複していない）。
- 展開後に `##` の行と `import competition` が残らない。
- Rust の解答に対する `cpt` の既存のテストがすべて通る。
- 言語の選択（省略、両方にある、片方だけにある、拡張子）が上のとおりに決まる。
- 生成した雛形がそのままコンパイル・展開できる。既にある `nim.cfg` を上書きしない。
- 使えない問題名（`1`、`a-b`、`_a`、`a__b`、`Competition`）では何も作られず、終了コード 2 になる。
- `cpt test` の後に、解答の隣に実行ファイルが残らない。
- 解答側の制限に当たる書き方がすべて失敗する。
