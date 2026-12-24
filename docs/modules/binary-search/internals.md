# 整数範囲の二分探索の内部

[`first_true`・`last_true`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

```rust
pub trait BinarySearchInteger: Copy + Ord {
    fn midpoint_floor(self, upper: Self) -> Self;
    fn successor(self) -> Self;
}

pub trait BinarySearchRangeExt {
    type Integer: BinarySearchInteger;
    fn first_true(self, predicate: impl FnMut(Self::Integer) -> bool) -> Self::Integer;
    fn last_true(self, predicate: impl FnMut(Self::Integer) -> bool) -> Option<Self::Integer>;
}
```

- `BinarySearchInteger` は、組み込みの整数型すべてに実装している。独自の型に実装する場合は、`Ord` が整数の順序を表し、`midpoint_floor` が下側の中点を、`successor` が次の整数を返すようにする。
- `BinarySearchRangeExt` は `Range<T>` に実装し、同名の自由関数に委譲する。

## Nim での対応

範囲を `HSlice`、条件を `untyped` で受けるテンプレートにし、[ラムダの仕組み](../lazy-iterator/internals.md#ラムダ)で条件を展開する。両端を含む範囲 `lo .. hi` を直接狭めるので、`high(T)` を含む範囲でも次の値を計算しない。

## 正しさと計算量

`first_true` が探す位置を `boundary` とし、真がなければ `end` をその位置とする。探索中は `lo <= boundary <= hi` を保つ。初期値は `lo = start`、`hi = end`。`lo < hi` の間は `lo <= mid < hi` となる下側の中点を調べる。真なら境界は `mid` 以下なので `hi = mid`、偽なら境界は `mid` より右なので `lo = mid + 1` とする。毎回 `hi - lo` が小さくなり、`lo == hi` で境界が確定する。

`last_true` は判定を反転して同じ探索を行い、元の判定が真だった直近の中点を保存する。元の判定が真のときに限って `lo` を `mid + 1` へ進めるので、保存した値は常に新しい `lo` の一つ手前になる。終了時の `lo` は元の判定が最初に偽になる位置で、全真なら `end` になる。したがって保存した値が最後の真となる。一度も `lo` を進めない場合は真が存在せず、保存値は `None` のままになる。

組み込みの符号付き・符号なし整数型をすべて扱う。中点は `(lo & hi) + ((lo ^ hi) >> 1)` とする。数学上は `lo + hi = 2 × (lo & hi) + (lo ^ hi)` が成り立つ。符号付き整数の右シフトは負数も負の無限大方向に丸めるので、この式は負数同士や符号をまたぐ場合でも下側の中点になる。中点は端点の間に収まるため、式の加算も型の範囲に収まる。`mid < hi` なので `mid + 1` も表現できる。端点の和や区間の長さそのものは計算しない。

組み込み型ではどの演算も定数時間で、区間の長さを $n$ とすると、判定は最大 $\lfloor \log_2 n \rfloor + 1$ 回（空区間では 0 回）。追加のメモリは $O(1)$ 。

Nim 版は、範囲の幅を `uint64` で求め、その半分（端数は切り上げ）を `lo` に足して中点とする。幅は型の全範囲でも `uint64` に収まる。

## 検証条件

両方の言語で、次を確かめる。

- **固定ケース:** 空の範囲、長さ 1、負の範囲、全部が真、全部が偽。
- **不正な範囲:** 始端が終端より大きいとき、条件を呼ぶ前に失敗する。
- **型の端:** 組み込みの整数型ごとに、最小値・最大値を端とする範囲。
- **愚直解との比較:** 小さな範囲のすべてと、乱択の範囲で、線形探索と比べる。
- **判定の回数:** 上の上限を超えない。

| 観点 | Rust | Nim |
|---|---|---|
| 判定の回数 | `i128`・`u128` の最も広い範囲でも 128 回以下 | 64 ビットの範囲で数える |
| 範囲の形 | 半開区間 | `l ..< r` と `l .. r` で同じ候補を調べる。`firstTrue(l .. high(T), …)` で該当がなければ失敗 |
| 条件の形 | 外の変数を変えるクロージャ | 入れ子のラムダ、名前のある手続き |

## 検証の方法と結果

提出形は [整数の k 乗根](../../examples/library_checker_kth_root_integer.md)で確かめる。各公式入力（最大 500,000 問）を 10 秒に制限し、公式チェッカーで判定する。公式ケースの用意は [Library Checker で検証する](../../tools/library-checker.md)に従う。

```bash
# Rust
cargo test --test binary_search
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact kth_root_integer

# Nim
nim r --hints:off nim/tests/run.nim test_binary_search
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim kth_root_integer
```
