# 整数範囲の二分探索

## 使い方

単調な判定で、半開区間 `start..end` の境界を探す。自由関数と拡張メソッドは同じ契約を持つ。

```rust
use competition::{BinarySearchRangeExt, first_true};

let indices = [2, 5, 7, 11];
let left = first_true(0..indices.len(), |i| indices[i] >= 5);
let right = first_true(0..indices.len(), |i| indices[i] >= 11);
assert_eq!(right - left, 2);

assert_eq!((-8..3).last_true(|value| value < -2), Some(-3));
```

`first_true` は判定が偽から真の順になるとき、最初の真を返す。該当する値がなければ `end` を返す。`last_true` は判定が真から偽の順になるとき、最後の真を `Some` で返す。全真なら `Some(end の直前の値)`、該当する値がなければ `None` を返す。どちらも `end` を評価しない。空区間では判定を呼ばない。始端が終端より大きければパニックする。

## 正しさ

`first_true` が探す位置を `boundary` とし、真がなければ `end` をその位置とする。探索中は `lo <= boundary <= hi` を保つ。初期値は `lo = start`、`hi = end`。`lo < hi` の間は `lo <= mid < hi` となる下側の中点を調べる。真なら境界は `mid` 以下なので `hi = mid`、偽なら境界は `mid` より右なので `lo = mid + 1` とする。毎回 `hi - lo` が小さくなり、`lo == hi` で境界が確定する。

`last_true` は判定を反転して同じ探索を行い、元の判定が真だった直近の中点を保存する。元の判定が真のときに限って `lo` を `mid + 1` へ進めるので、保存した値は常に新しい `lo` の一つ手前になる。終了時の `lo` は元の判定が最初に偽になる位置で、全真なら `end` になる。したがって保存した値が最後の真となる。一度も `lo` を進めない場合は真が存在せず、保存値は `None` のままになる。

## 整数型と計算量

組み込みの符号付き・符号なし整数型をすべて扱う。中点は `(lo & hi) + ((lo ^ hi) >> 1)` とする。数学上は `lo + hi = 2 × (lo & hi) + (lo ^ hi)` が成り立つ。符号付き整数の右シフトは負数も負の無限大方向に丸めるので、この式は負数同士や符号をまたぐ場合でも下側の中点になる。中点は端点の間に収まるため、式の加算も型の範囲に収まる。`mid < hi` なので `mid + 1` も表現できる。端点の和や区間の長さそのものは計算しない。

`BinarySearchInteger` を独自の型に実装する場合は、`Ord` が整数の順序を表し、中点と次の整数が上記の契約を満たす必要がある。組み込み型では両方の演算が定数時間で、区間の数学上の長さを `n` とすると判定は最大 `floor(log2(n)) + 1` 回（空区間では 0 回）。追加メモリは `O(1)`。

## 提出形の検証

[Library Checker の Kth Root (Integer)](https://judge.yosupo.jp/problem/kth_root_integer)（問題 ID `kth_root_integer`）の [提出例](../examples/library_checker_kth_root_integer.rs) では、`base^k <= a` を満たす最大の `base` を `last_true` で求める。`k >= 1` なので `0` は常に条件を満たす。終端の `a + 1` は `u128` で表す。`checked_pow` がオーバーフローを返した場合、数学上のべきは `a` より大きいため判定を偽とする。

[Library Checker で検証する](library-checker.md) の手順で上流を取得し、ケースを生成する。

```
python3 .library-checker/problems/generate.py -p kth_root_integer
```

同じ手順の環境変数を指定し、次のテストを実行する。

```
cargo test --test library_checker -- --ignored --exact kth_root_integer
```

テストは doc コメントを省いた単一ファイルを `rustc --edition=2024 -O` でコンパイルする。各公式入力（最大 500,000 問）を 10 秒に制限して実行し、公式チェッカーで出力を確認する。
