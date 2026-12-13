# Library Checker で検証する

導入確認には [A + B](https://judge.yosupo.jp/problem/aplusb)（問題 ID `aplusb`）を使う。提出ファイルは [`examples/library_checker_aplusb.rs`](../examples/library_checker_aplusb.rs) に置く。

## 必要なツール

Git、Bash、Rust 2024 edition に対応する `rustc`、Python 3.8 以降、C++17 に対応し `__int128_t` が使える `g++` または `clang++` が必要。次の手順は Linux で確認した。上流の生成ツールについては [Library Checker Problems の README](https://github.com/yosupo06/library-checker-problems/blob/6a94d97d96c5857de0c4b2a96ff85b49062ce9d3/README.md) を参照する。

## 公式ケースを生成する

リポジトリのルートで実行する。確認に使った上流コミットを一時ディレクトリに取得し、`aplusb` の入力、期待出力、公式チェッカーを生成する。Python の `colorlog` は色付きログ用で、未導入でもケースを生成できる。

```bash
lc_root=$(mktemp -d)
lc_problems="$lc_root/library-checker-problems"
git init --quiet "$lc_problems"
git -C "$lc_problems" fetch --depth=1 \
  https://github.com/yosupo06/library-checker-problems.git \
  6a94d97d96c5857de0c4b2a96ff85b49062ce9d3
git -C "$lc_problems" checkout --quiet --detach FETCH_HEAD
(cd "$lc_problems" && python3 generate.py -p aplusb)
```

## 提出形をコンパイルして検証する

```bash
bash scripts/verify-library-checker-aplusb.sh "$lc_problems"
```

スクリプトは Rust ファイルを単体でコンパイルし、各入力に対する実出力を公式チェッカーに渡す。成功時は `aplusb: 12 ケース成功` と表示する。失敗時は終了コードが非ゼロになり、ケースの実行や判定に失敗した場合は `aplusb` とケース名を表示する。入力は `$lc_problems/sample/aplusb/in/` にある。
