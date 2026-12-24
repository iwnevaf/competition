# VS Code の開発環境

解答用プロジェクト（`contest/`）を VS Code で書くための手順。保存時に rustfmt で整形され、rust-analyzer が `competition` ライブラリの関数・型・doc コメントを補完に出す状態にする。解答用プロジェクトと雛形については [解答用プロジェクトと提出用の展開](bundle.md) を参照。

## 手順

### 1. rustup と VS Code の拡張機能を入れる

- [rustup](https://rustup.rs/) で Rust を入れる。ライブラリのリポジトリ（`competition/`）は既定のツールチェーンを使うので、rustfmt と clippy を足しておく（rustup の profile が `minimal` だと入らない）。

  ```sh
  rustup component add rustfmt clippy
  ```

- VS Code の拡張機能 **rust-analyzer**（ID: `rust-lang.rust-analyzer`）を入れる。
- Nim で書く場合は、Nim の拡張機能（ID: `nimlang.nimlang`）を入れる。以下の手順は Rust のもので、Nim の補完と doc コメントの表示は確かめていない。

### 2. 解答用プロジェクトを作る

```sh
cargo install --path competition/cpt
cpt new a
```

`competition` の隣に `contest/` ができる。雛形の `rust-toolchain.toml` は次のとおりで、`contest/` で初めて `cargo` を実行したときに、rustup が 1.89.0 と 3 つのコンポーネントを入れる。

```toml
[toolchain]
channel = "1.89.0"
components = ["rust-analyzer", "rustfmt", "clippy"]
```

| コンポーネント | 用途 |
|---|---|
| `rust-analyzer` | 拡張機能が同梱の rust-analyzer の代わりにこれを使う。同梱版は 1.89.0 には新しすぎて警告が出る（#128）。 |
| `rustfmt` | 保存時の整形と `cargo fmt` |
| `clippy` | `cargo clippy` |

**既にある `contest/` は自動では更新されない。** `cpt new` は `rust-toolchain.toml` がない場合だけコピーするため、古い雛形から作った `contest/` では `components` の行を上の内容に書き換える。書き換えずに入れるなら次でもよい。

```sh
rustup component add --toolchain 1.89.0 rust-analyzer rustfmt clippy
```

確認:

```sh
cd contest
cargo fmt --check     # 'rustfmt' is not installed … が出なければよい
cargo clippy
```

### 3. `contest/` をフォルダーとして開く

```sh
code contest
```

**`Cargo.toml` と `rust-toolchain.toml` がある `contest/` 自体を開く。** 拡張機能は、開いたフォルダーの直下に `rust-toolchain.toml` があるときだけ、そのフォルダーで `rustup which rust-analyzer` を実行して 1.89.0 の rust-analyzer を使う。ホームディレクトリなど親のフォルダーを開くと、同梱版が使われたり、プロジェクトが見つからなかったりする。

ライブラリも同時に編集するときは、`ファイル > フォルダーをワークスペースに追加` で `competition/` と `contest/` を両方ルートにしたマルチルートワークスペースにする。それぞれのフォルダーで適したツールチェーンが使われる。

### 4. 保存時の整形を有効にする

ユーザー設定（`Ctrl+Shift+P` → `Preferences: Open User Settings (JSON)`）に次を足す。

```jsonc
{
  "[rust]": {
    "editor.defaultFormatter": "rust-lang.rust-analyzer",
    "editor.formatOnSave": true
  }
}
```

rust-analyzer は、プロジェクトのツールチェーンの rustfmt を呼んで整形する。ほかの Rust 用の拡張機能が整形を担当しないように、`defaultFormatter` を明示する。

保存時の検査を clippy にしたい場合は、`"rust-analyzer.check.command": "clippy"` も足す。

## 補完の確かめ方

`contest/src/bin/a.rs` を開き、次を試す。

- `solve` の中で `UnionFind::` と打つと `new` などが候補に出る。候補やホバーにライブラリの doc コメント（前提条件・計算量）が表示される。
- 雛形の `use competition::*;` があるので、ライブラリが再公開している名前はそのまま補完に出る。`use` を消した状態で `gcd` と打っても、候補を選ぶと `use competition::…;` が自動で追加される。
- `gcd` の上で `F12`（定義へ移動）を押すと、`competition/src/` のソースが開く。

ライブラリは `path` 依存なので、`competition/` 側の変更は `contest/` の補完にすぐ反映される（rust-analyzer は保存時に読み直す）。

## うまくいかないとき

rust-analyzer のログは、出力パネル（`Ctrl+Shift+U`）の `rust-analyzer Language Server` で見られる。設定を変えたら `Ctrl+Shift+P` → `rust-analyzer: Restart server` で読み直す。

| 症状 | 原因と対処 |
|---|---|
| `…is using an outdated toolchain version…` という通知 | 同梱の rust-analyzer が使われている。`rust-toolchain.toml` に `rust-analyzer` コンポーネントがあるか、開いたフォルダーが `contest/` 自体かを確かめる。 |
| 保存しても整形されない、`rustfmt is not installed` のエラー | 1.89.0 に rustfmt がない。手順 2 のとおり `components` を更新するか、`rustup component add` する。 |
| `Failed to discover workspace`、補完がまったく出ない | `Cargo.toml` のないフォルダーを開いている。手順 3 のとおり `contest/` を開く。 |
| `competition` の名前だけ補完されない | `contest/Cargo.toml` の `competition = { path = "../competition" }` の場所に `competition/` があるかを確かめる。 |

## 確認した環境

2026-12-20 に、Linux・VS Code の rust-analyzer 拡張機能 0.3.3154 で次を確かめた。

- 雛形から作った `contest/` で、`rustfmt` を追加する前は `cargo fmt` が `'rustfmt' is not installed for the toolchain '1.89.0-…'` で失敗した。
- `rustup run 1.89.0 rust-analyzer analysis-stats .` を `contest/` で実行し、`competition` を含めて解析できた。
- 拡張機能が、ワークスペースのフォルダー直下の `rust-toolchain.toml` を見て `rustup which rust-analyzer` の結果を使う実装であることを、拡張機能のソースで確かめた。
