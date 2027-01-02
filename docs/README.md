# 目次

各モジュールの文書には、`solve` から呼び出す型と操作の定義を、Rust と Nim の両方について書いている。環境構築とツールの使い方は[リポジトリの README](../README.md) にある。

例題は[例題の一覧](examples/README.md)にまとめる。

## 代数と数

- [モノイド](modules/monoid/README.md)
- [代数構造](modules/algebra/README.md)
- [繰り返し二乗法](modules/binary-power/README.md)
- [整数の補助（GCD・LCM・除算）](modules/integer/README.md)
- [有理数](modules/rational/README.md)
- [素数を法とする有限体](modules/prime-field/README.md)
- [遅延評価する有限体（LazyFp）](modules/lazy-prime-field/README.md)（未実装）
- [階乗の表と二項係数](modules/factorial-table/README.md)（未実装）
- [素数の篩・素因数分解・約数の列挙](modules/prime-factorization/README.md)

## 列と区間

- [整数範囲の二分探索](modules/binary-search/README.md)
- [座標圧縮](modules/coordinate-compression/README.md)
- [chmin・chmax](modules/chmin-chmax/README.md)
- [max・min](modules/min-max/README.md)
- [累積和](modules/prefix-sums/README.md)
- [セグメント木](modules/segment-tree/README.md)
- [Fenwick 木](modules/fenwick-tree/README.md)
- [区間の集約（fold）](modules/fold/README.md)

## コレクション

- [コレクションの共通操作](modules/collection/README.md)
- [カウントテーブル](modules/count-table/README.md)
- [Union Find](modules/union-find/README.md)
- [順序付きの表と集合（SortedTable・SortedSet、Nim）](modules/sorted-table/README.md)
- [遅延イテレータ（Nim）](modules/lazy-iterator/README.md)

## グラフとグリッド

- [グラフ表現（隣接リスト）](modules/graph/README.md)
- [幅優先探索（BFS）・0-1 BFS](modules/bfs/README.md)
- [深さ優先探索（DFS）](modules/dfs/README.md)
- [Dijkstra 法](modules/dijkstra/README.md)
- [グリッド](modules/grid/README.md)

## 入出力

- [入力の読み取り（Scanner）](modules/scanner/README.md)
- [出力の定型（Yes/No・-1・1 行出力）](modules/output-templates/README.md)

## ツールと検証

- [解答用プロジェクトと提出用の展開](tools/bundle.md)
- [解答用プロジェクトのコマンド（cpt）](tools/cpt.md)
- [Nim の解答と提出](tools/nim-submission.md)
- [VS Code の開発環境](tools/vscode.md)
- [Library Checker で検証する](tools/library-checker.md)
- [自作の例題で検証する](tools/self-made-problems.md)

## Nim

- [Nim 版ライブラリ](nim/README.md)
- [Nim 版の規約](nim/conventions.md)
