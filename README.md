# competition

競技プログラミング用の Rust・Nim ライブラリと、解答を書いて提出するためのツール。どのモジュールも、Rust と Nim で名前とインターフェースをそろえている。

- [モジュールの目次](docs/README.md): 型と操作の定義
- [例題の一覧](docs/examples/README.md): 問題文と、Rust・Nim の実装例

```rust
use competition::*;

fn solve(sc: &mut Scanner) {
    let (h, _w) = (sc.usize(), sc.usize());
    let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
    let s = board.positions().find(|&p| board[p] == b'S').unwrap();
    let t = board.positions().find(|&p| board[p] == b'G').unwrap();
    let g = board.to_graph(Dirs::Four, |&c| c != b'#');
    g.bfs_distance([board.id(s)], board.id(t)).to_signed_or_minus_one().println();
}
```

```nim
import competition

proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  let board = sc.readSeq(h, s => s.nextString).toGrid
  let s = board.positions.find(p => board[p] == 'S').get
  let t = board.positions.find(p => board[p] == 'G').get
  let g = board.toGraph(Dirs.Four, c => c != '#')
  echo g.bfsDistance([board.id(s)], board.id(t)).orMinusOne
```

## 環境構築

### 必要なもの

| 用途 | 必要なもの |
|---|---|
| 共通 | Git、[rustup](https://rustup.rs/) で入れた Rust 1.89 以上（`cpt` が Rust 製なので、Nim だけを使う場合も要る） |
| Nim の解答 | [Nim](https://nim-lang.org/install.html) 2.2.4（版を指定して入れるには、[choosenim](https://github.com/nim-lang/choosenim) で `choosenim 2.2.4` とする）と、C++ コンパイラ（`g++` など） |
| エディタ | VS Code と、拡張機能 rust-analyzer（Nim では nim-lang の `nimlang.nimlang`）。[設定の手順](docs/tools/vscode.md) |

解答用プロジェクトの Rust は、AtCoder に合わせた 1.89.0 で、最初に `cargo` を実行したときに rustup が入れる。

### 手順

```bash
git clone https://github.com/iwnevaf/competition.git
cargo install --path competition/cpt   # cpt コマンドを入れる

cpt new a                 # Rust の解答 contest/src/bin/a.rs を作る
cpt new --lang nim b      # Nim の解答 contest/nim/b.nim を作る
```

`competition` の隣に、解答用プロジェクト `contest/` ができる。場所は環境変数 `CONTEST_DIR` で変えられる。`competition` の隣以外に置くときは、`contest/Cargo.toml` の `competition` の `path` も直す。エディタでは `contest/` を開く。

```text
competition/          このリポジトリ
contest/              解答用プロジェクト
  src/bin/a.rs        Rust の解答
  nim/b.nim           Nim の解答
  cases/a/1.in        テストケース
```

ライブラリを更新するには、`competition` で `git pull` する。`cpt` にも変更があれば、`cargo install --path cpt` をやり直す。

## ツールの使い方

解答の作成から提出までを `cpt` で行う（Windows には対応しない）。どのディレクトリからでも、問題名だけで呼べる。

| コマンド | すること |
|---|---|
| `cpt new a b c` | テンプレートから解答を作る。Nim では `--lang nim` を付ける。既にある解答は変えない |
| `cpt add a` | 問題ページのサンプルを貼り付けて、テストケースを追加する。入力、期待出力の順に貼り、それぞれ Ctrl-D で終える |
| `cpt test a` | すべてのテストケースで実行し、判定する |
| `cpt test a 1 -t 5` | ケース `1` だけを、時間制限 5 秒で実行する（既定は 2 秒） |
| `cpt test a -e 1e-6` | 浮動小数の誤差を許して比べる |
| `cpt test a --debug` | debug ビルドで実行し、オーバーフローなどを見つける |
| `cpt test a --bundled` | 提出用に展開したコードで検証する |
| `cpt bundle a -o submit.rs` | 解答とライブラリを、提出用の 1 つのファイルにまとめる |

同じ問題名の解答が Rust と Nim の両方にあるときは、`cpt test` と `cpt bundle` にも `--lang rust` か `--lang nim` を付ける。

### 提出用の展開（バンドル）

ジャッジでは `use competition::*;`・`import competition` を使えないので、`cpt bundle` でライブラリの中身を解答のファイルに埋め込む。

```bash
cpt bundle a -o submit.rs                # AtCoder など。ライブラリ全体を埋め込む
cpt bundle a --codeforces -o submit.rs   # Codeforces。使うモジュールだけに絞る（Rust のみ）
cpt bundle b -o submit.nim               # Nim
```

- 展開したコードをコンパイルして確かめてから出力する。失敗したときは、出力ファイルを作らない。
- 先頭に、使った版のライブラリの URL をコメントで入れる。そのため、`competition` に未公開の変更があると失敗する。手元で試すだけなら `--allow-unpublished` を付ける。
- AtCoder の ABC・ARC・AGC では、[AtCoder 生成AI対策ルール](https://info.atcoder.jp/entry/llm-rules-ja)に従って、コンテスト開始前に公開した版を使う。

詳しい仕様は、[cpt](docs/tools/cpt.md)・[Rust の展開](docs/tools/bundle.md)・[Nim の解答と提出](docs/tools/nim-submission.md)にある。

## 設計思想

- **解法の流れをそのまま書く。** 解法を思いついたら、`solve` に関数呼び出しを並べるだけで書けるようにする。欲しい呼び出し方を先に決め、それに合わせてライブラリを作る。
- **差し替えやすくする。** 同じことをする実装は、引数・戻り値・境界の扱いをそろえる。セグメント木を Fenwick 木に替えるときも、呼び出し側はほとんど変わらない。
- **書き間違いを減らす。** 単位元の指定や添字のずれのように間違えやすい部分は、ライブラリが引き受ける。前提に反する使い方は、黙って誤った値を返さず、できるだけその場で失敗させる。
- **2 つの言語で同じように使う。** 名前と契約を Rust と Nim でそろえる。片方にしかないものは、標準の機能で足りる場合などに限る。
- **定義を読めば使える。** 各操作の文書には、何を受け取って何を返すかを数学的に定義する。エディタの補完に出る説明にも、同じ定義を書く。
- **仕組みを理解して使う。** 正しさの理由、計算量、設計の判断を `internals.md` に残し、後から追えるようにする。
- **テストで確かめる。** 境界ケース、愚直解との比較、制約上限の入力で検証する。提出する形のコードも、サンプルや [Library Checker](https://judge.yosupo.jp/) のケースで確かめる。

## 開発

開発の規則は [AGENTS.md](AGENTS.md) にまとめている。主な検証のコマンドは次のとおりで、`competition` の中で実行する。

```bash
cargo test --release --workspace         # Rust 版と cpt
cargo clippy --workspace --all-targets

nim r --hints:off nim/tests/run.nim            # Nim 版のテスト
nim r --hints:off nim/tests/submission.nim     # Nim の提出例
```

[Library Checker での検証](docs/tools/library-checker.md)と[自作の例題での検証](docs/tools/self-made-problems.md)には、別に手順がある。
