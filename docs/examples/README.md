# 例題

例題ごとに、問題文と Rust・Nim の実装例を示す。書き方と検証の方法は[自作の例題で検証する](../tools/self-made-problems.md#例題の文書)に置く。

## 代数と数

| 例題 | 使うモジュール | 出典 |
|---|---|---|
| [行列のべき乗](library_checker_pow_of_matrix.md) | [モノイド](../modules/monoid/README.md)・[繰り返し二乗法](../modules/binary-power/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [配列の総和・最小値・最大値](algebra_additive_min_max.md) | [代数構造](../modules/algebra/README.md)・[繰り返し二乗法](../modules/binary-power/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [約分と切り上げ](integer_gcd_ceil_div.md) | [整数の補助](../modules/integer/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [分数の和と傾きの種類数](rational_fraction_sum.md) | [有理数](../modules/rational/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [比の降順ソート](lazy_rational_ratio_sort.md) | [有理数](../modules/rational/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [行列の積](library_checker_matrix_product.md) | [素数を法とする有限体](../modules/prime-field/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [多数の二項係数](binomial_queries.md)（未実装） | [階乗の表と二項係数](../modules/factorial-table/README.md)・[素数を法とする有限体](../modules/prime-field/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [大きい n の二項係数](binomial_single.md)（未実装） | [階乗の表と二項係数](../modules/factorial-table/README.md)・[素数を法とする有限体](../modules/prime-field/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [分数の和（剰余）](lazy_fp_fraction_sum.md)（未実装） | [遅延評価する有限体](../modules/lazy-prime-field/README.md)・[素数を法とする有限体](../modules/prime-field/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [連分数の値（剰余）](lazy_fp_continued_fraction.md)（未実装） | [遅延評価する有限体](../modules/lazy-prime-field/README.md)・[素数を法とする有限体](../modules/prime-field/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [多数の値の素因数分解](prime_factorize.md) | [素数の篩・素因数分解・約数の列挙](../modules/prime-factorization/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [約数の列挙](prime_divisors.md) | [素数の篩・素因数分解・約数の列挙](../modules/prime-factorization/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [素数の列挙](library_checker_enumerate_primes.md) | [素数の篩・素因数分解・約数の列挙](../modules/prime-factorization/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |

## 列と区間

| 例題 | 使うモジュール | 出典 |
|---|---|---|
| [整数の k 乗根](library_checker_kth_root_integer.md) | [整数範囲の二分探索](../modules/binary-search/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [区間に現れる値の種類数](library_checker_static_range_count_distinct.md) | [座標圧縮](../modules/coordinate-compression/README.md)・[カウントテーブル](../modules/count-table/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [階段を上る最小費用](chmin_dp.md) | [chmin・chmax](../modules/chmin-chmax/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [3 つの整数の最大値と最小値の差](min_max_range.md) | [max・min](../modules/min-max/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [一次関数の区間合成](prefix_sums_composite.md) | [累積和](../modules/prefix-sums/README.md)・[モノイド](../modules/monoid/README.md)・[素数を法とする有限体](../modules/prime-field/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [文字の出現回数](prefix_sums_count.md) | [累積和](../modules/prefix-sums/README.md)・[遅延イテレータ](../modules/lazy-iterator/README.md)（Nim）・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [静的な区間和](library_checker_static_range_sum.md) | [累積和](../modules/prefix-sums/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [一点代入・区間の一次関数合成](library_checker_point_set_range_composite.md) | [セグメント木](../modules/segment-tree/README.md)・[モノイド](../modules/monoid/README.md)・[素数を法とする有限体](../modules/prime-field/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [一点加算・区間和](library_checker_point_add_range_sum.md) | [セグメント木](../modules/segment-tree/README.md)・[Fenwick 木](../modules/fenwick-tree/README.md)・[代数構造](../modules/algebra/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [一点更新・区間の最小値](segment_tree_range_min.md) | [セグメント木](../modules/segment-tree/README.md)・[代数構造](../modules/algebra/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [一点の更新と区間和](fenwick_point_updates.md) | [Fenwick 木](../modules/fenwick-tree/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [増加部分列の重みの最大値](fenwick_max_increasing_sum.md) | [Fenwick 木](../modules/fenwick-tree/README.md)・[座標圧縮](../modules/coordinate-compression/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [転倒数](fenwick_inversion.md) | [Fenwick 木](../modules/fenwick-tree/README.md)・[座標圧縮](../modules/coordinate-compression/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |

## コレクション

| 例題 | 使うモジュール | 出典 |
|---|---|---|
| [代入・加算・上限の適用](collection_updates.md) | [コレクションの共通操作](../modules/collection/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [出席人数](set_membership.md) | [コレクションの共通操作](../modules/collection/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [連想配列](library_checker_associative_array.md) | [コレクションの共通操作](../modules/collection/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [在庫数の上書き](set_counts.md) | [カウントテーブル](../modules/count-table/README.md)・[コレクションの共通操作](../modules/collection/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [連結性の判定](library_checker_unionfind.md) | [Union Find](../modules/union-find/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |

## グラフとグリッド

| 例題 | 使うモジュール | 出典 |
|---|---|---|
| [隣接リストで BFS を手書きする](graph_bfs.md) | [グラフ](../modules/graph/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [1 点への最小辺数](bfs_target.md) | [幅優先探索](../modules/bfs/README.md)・[グラフ](../modules/graph/README.md)・[出力の定型](../modules/output-templates/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [単一始点の距離](bfs_distance.md) | [幅優先探索](../modules/bfs/README.md)・[グラフ](../modules/graph/README.md)・[出力の定型](../modules/output-templates/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [最も近い始点までの距離](bfs_multi_source.md) | [幅優先探索](../modules/bfs/README.md)・[グラフ](../modules/graph/README.md)・[出力の定型](../modules/output-templates/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [最短路の復元（辺の本数）](bfs_shortest_path.md) | [幅優先探索](../modules/bfs/README.md)・[グラフ](../modules/graph/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [重みが 0 か 1 の 1 点への距離](zero_one_bfs_target.md) | [幅優先探索](../modules/bfs/README.md)・[グラフ](../modules/graph/README.md)・[出力の定型](../modules/output-templates/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [重みが 0 か 1 の最短路](zero_one_bfs_shortest_path.md) | [幅優先探索](../modules/bfs/README.md)・[グラフ](../modules/graph/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [重みが 0 か 1 の距離](zero_one_bfs_distance.md) | [幅優先探索](../modules/bfs/README.md)・[グラフ](../modules/graph/README.md)・[出力の定型](../modules/output-templates/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [DFS の訪問順](dfs_order.md) | [深さ優先探索](../modules/dfs/README.md)・[グラフ](../modules/graph/README.md)・[出力の定型](../modules/output-templates/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [二部グラフの判定](dfs_bipartite.md) | [深さ優先探索](../modules/dfs/README.md)・[グラフ](../modules/graph/README.md)・[出力の定型](../modules/output-templates/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [木の最大重み独立集合](dfs_independent_set.md) | [深さ優先探索](../modules/dfs/README.md)・[グラフ](../modules/graph/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [木の直径](library_checker_tree_diameter.md) | [深さ優先探索](../modules/dfs/README.md)・[グラフ](../modules/graph/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [連結成分の列挙](dfs_connected_components.md) | [深さ優先探索](../modules/dfs/README.md)・[グラフ](../modules/graph/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [部分木の大きさ](dfs_subtree_size.md) | [深さ優先探索](../modules/dfs/README.md)・[グラフ](../modules/graph/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [1 点への最小の運賃](dijkstra_distance.md) | [Dijkstra 法](../modules/dijkstra/README.md)・[グラフ](../modules/graph/README.md)・[出力の定型](../modules/output-templates/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [最も近い病院までの距離](dijkstra_distances.md) | [Dijkstra 法](../modules/dijkstra/README.md)・[グラフ](../modules/graph/README.md)・[出力の定型](../modules/output-templates/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [最短路の復元（重み付き）](library_checker_shortest_path.md) | [Dijkstra 法](../modules/dijkstra/README.md)・[グラフ](../modules/graph/README.md)・[入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [8 方向で連結な塊の数](grid_components.md) | [グリッド](../modules/grid/README.md)・[深さ優先探索](../modules/dfs/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [8 近傍の地雷の数](grid_mine_count.md) | [グリッド](../modules/grid/README.md)・[入力の読み取り](../modules/scanner/README.md)・[遅延イテレータ](../modules/lazy-iterator/README.md)（Nim） | 自作 |
| [囲まれた空きマスの数](grid_enclosed.md) | [グリッド](../modules/grid/README.md)・[幅優先探索](../modules/bfs/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [壁を壊す回数の最小値](grid_wall_break.md) | [グリッド](../modules/grid/README.md)・[幅優先探索](../modules/bfs/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [盤面の回転](grid_rotate.md) | [グリッド](../modules/grid/README.md)・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [迷路の最短手数](grid_maze.md) | [グリッド](../modules/grid/README.md)・[幅優先探索](../modules/bfs/README.md)・[入力の読み取り](../modules/scanner/README.md)・[出力の定型](../modules/output-templates/README.md) | 自作 |

## 入出力

| 例題 | 使うモジュール | 出典 |
|---|---|---|
| [A + B](library_checker_aplusb.md) | [入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [多数の A + B](library_checker_many_aplusb.md) | [入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [多数の A + B（128 ビット）](library_checker_many_aplusb_128bit.md) | [入力の読み取り](../modules/scanner/README.md) | Library Checker |
| [数当て](scanner_guess_number.md) | [入力の読み取り](../modules/scanner/README.md)・[整数範囲の二分探索](../modules/binary-search/README.md) | 自作 |
| [整数の総和](scanner_signed_sum.md) | [入力の読み取り](../modules/scanner/README.md) | 自作 |
| [盤面への照会](scanner_grid_query.md) | [入力の読み取り](../modules/scanner/README.md) | 自作 |
| [さまざまな値の出力](display_line_types.md) | [出力の定型](../modules/output-templates/README.md) | 自作 |
| [値の位置の照会](queries_or_minus_one.md) | [出力の定型](../modules/output-templates/README.md)・[遅延イテレータ](../modules/lazy-iterator/README.md)（Nim）・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [昇順かどうかの判定](yes_no_sorted.md) | [出力の定型](../modules/output-templates/README.md)・[遅延イテレータ](../modules/lazy-iterator/README.md)（Nim）・[入力の読み取り](../modules/scanner/README.md) | 自作 |
| [条件を満たす最初の位置](first_index_or_minus_one.md) | [出力の定型](../modules/output-templates/README.md)・[遅延イテレータ](../modules/lazy-iterator/README.md)（Nim）・[入力の読み取り](../modules/scanner/README.md) | 自作 |
