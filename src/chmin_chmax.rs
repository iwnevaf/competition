/// 比較を 1 回行い、`value < *target` なら代入して `true` を返す。
/// 同値・比較不能の場合を含め、更新しなければ `false` を返す。
pub fn chmin<T: PartialOrd>(target: &mut T, value: T) -> bool {
    if value < *target {
        *target = value;
        true
    } else {
        false
    }
}

/// 比較を 1 回行い、`value > *target` なら代入して `true` を返す。
/// 同値・比較不能の場合を含め、更新しなければ `false` を返す。
pub fn chmax<T: PartialOrd>(target: &mut T, value: T) -> bool {
    if value > *target {
        *target = value;
        true
    } else {
        false
    }
}

/// 最小値・最大値の更新をメソッドとして呼び出す。
pub trait ChminChmax: PartialOrd + Sized {
    /// [`chmin`](fn@chmin) と同じ。
    fn chmin(&mut self, value: Self) -> bool {
        chmin(self, value)
    }

    /// [`chmax`](fn@chmax) と同じ。
    fn chmax(&mut self, value: Self) -> bool {
        chmax(self, value)
    }
}

impl<T: PartialOrd> ChminChmax for T {}

/// 候補値、更新先の順に各式を 1 回だけ評価し、[`chmin`](fn@chmin) の結果を返す。
/// `chmin!(dp[i], dp[j] + cost)` のように同じ配列を参照できる。
#[macro_export]
macro_rules! chmin {
    ($target:expr, $value:expr $(,)?) => {{
        let __competition_candidate = $value;
        $crate::chmin(&mut $target, __competition_candidate)
    }};
}

/// 候補値、更新先の順に各式を 1 回だけ評価し、[`chmax`](fn@chmax) の結果を返す。
/// `chmax!(dp[i], dp[j] + cost)` のように同じ配列を参照できる。
#[macro_export]
macro_rules! chmax {
    ($target:expr, $value:expr $(,)?) => {{
        let __competition_candidate = $value;
        $crate::chmax(&mut $target, __competition_candidate)
    }};
}
