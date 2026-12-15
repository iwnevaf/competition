# chmin・chmax

変数を「より小さい（大きい）値で更新する」操作を 1 行で書き、更新したかどうかを戻り値で受け取る。動的計画法の遷移や最小値・最大値の更新で、`if` を書き間違えないようにする。

## 抽象版のインターフェース

```rust
/// `value < *target` のとき `*target = value` として `true` を返す。そうでなければ何もせず `false`。
pub fn chmin<T: PartialOrd>(target: &mut T, value: T) -> bool;
/// `value > *target` のとき `*target = value` として `true` を返す。そうでなければ何もせず `false`。
pub fn chmax<T: PartialOrd>(target: &mut T, value: T) -> bool;
```

自由関数が抽象版で、次の二つが薄いラッパー（ヘルパー）である。

```rust
/// `x.chmin(v)`・`x.chmax(v)`。`T: PartialOrd` すべてに実装する。
pub trait ChminChmax: PartialOrd + Sized {
    fn chmin(&mut self, value: Self) -> bool;
    fn chmax(&mut self, value: Self) -> bool;
}

/// `chmin!(target, value)`・`chmax!(target, value)`。
/// `let v = value; chmin(&mut target, v)` に展開する（`value` を先に評価する）。
macro_rules! chmin { ($target:expr, $value:expr) => { /* ... */ }; }
macro_rules! chmax { ($target:expr, $value:expr) => { /* ... */ }; }
```

マクロは `#[macro_export]` でクレート直下に置き、`competition::chmin!` として呼ぶ。

## 契約

- 比較は厳密な大小（`<`・`>`）で行う。値が等しいときは更新せず `false` を返す。同値でも区別できる型では、元の値が残る。
- `PartialOrd` で足りるので、`f64` も使える。比較が成り立たない場合（`NaN` を含むとき）は更新せず `false` を返す。
- 計算量は比較 1 回と、更新時の代入 1 回。

## 提出例の比較

[提出例](../examples/chmin_dp.rs) では、1 段または 2 段ずつ進むときの最小費用を求める。出発点の費用を 0 とし、各段への最後の移動をすべて試して最小値を更新する。費用の総和が `u64` に収まるとき、時間・空間計算量はともに O(n)。

配列の要素を、同じ配列の別の要素から求めた値で更新する動的計画法の遷移（`dp: Vec<i64>`）が代表的な使い方である。この形は、自由関数でもメソッドでも、そのままではコンパイルできない。対象の可変借用が引数の評価より先に行われ、引数の `dp[j]` と衝突するため（`E0502`、rustc 1.99.1 で確認）。

```rust
chmin(&mut dp[i], dp[j] + cost);                  // 抽象版: コンパイルエラー
dp[i].chmin(dp[j] + cost);                        // メソッド形: コンパイルエラー

let v = dp[j] + cost; chmin(&mut dp[i], v);       // 抽象版: 値を先に変数へ
let v = dp[j] + cost; dp[i].chmin(v);             // メソッド形: 同上
chmin!(dp[i], dp[j] + cost);                      // マクロ形: 値を先に評価するので 1 行で書ける

if dp[j] + cost < dp[i] { dp[i] = dp[j] + cost; } // 使わない場合（式を 2 回書く）

// 変数が対象なら、メソッド形で足りる
if best.chmax(score) { argmax = i; }
```

- 配列の要素を対象にする場合、抽象版・メソッド形は 1 文を 2 文に分ける必要がある。マクロ形はこれを 1 行にし、式の書き間違い（比較と代入の食い違い）もなくせる。
- 変数が対象の場合は、メソッド形が最も短く、`best.` の補完から探せる。

以上より、メソッド形とマクロ形をヘルパーとして採用する（複数の例題で同じ書き方が繰り返される、書き間違えやすい箇所をなくす、の基準による）。

## 検証条件

Library Checker に対応する問題はない。

- 更新される場合（`value` が小さい／大きい）と、されない場合（大きい／小さい）。
- 値が等しい場合に `false` を返し、元の値が残ること（等値判定と順序比較の両方にキーだけを使い、別の識別子も持つ構造体で確かめる）。
- 各整数型の最小値・最大値の境界。
- `f64`: 通常の値、`NaN` を `target` または `value` に渡した場合に更新しないこと。
- 自由関数とメソッド形が同じ結果になること（乱択で比較）。
- 配列の要素に対して `chmin!(dp[i], dp[j] + cost)` がコンパイルでき、`dp[j]` の更新前の値で比較すること。マクロが対象の式を 1 回だけ評価すること（副作用のある添字式で確かめる）。
