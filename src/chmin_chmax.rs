/// `*target` を、`value` の方が小さければ `value` に置き換え、置き換えたかを返す。
///
/// 等しいときや、`NaN` のように比較できないときは変えずに `false` を返す。比較は 1 回だけ行う。
///
/// 同じ配列の要素から求めた値で更新するなら、マクロの [`chmin!`](macro@crate::chmin) を使う。
///
/// ```
/// use competition::chmin;
/// let mut x = 3;
/// assert!(chmin(&mut x, 1));
/// assert_eq!(x, 1);
/// ```
pub fn chmin<T: PartialOrd>(target: &mut T, value: T) -> bool {
    if value < *target {
        *target = value;
        true
    } else {
        false
    }
}

/// `*target` を、`value` の方が大きければ `value` に置き換え、置き換えたかを返す。
///
/// 等しいときや、`NaN` のように比較できないときは変えずに `false` を返す。比較は 1 回だけ行う。
///
/// 同じ配列の要素から求めた値で更新するなら、マクロの [`chmax!`](macro@crate::chmax) を使う。
///
/// ```
/// use competition::chmax;
/// let mut x = 3;
/// assert!(chmax(&mut x, 5));
/// assert_eq!(x, 5);
/// ```
pub fn chmax<T: PartialOrd>(target: &mut T, value: T) -> bool {
    if value > *target {
        *target = value;
        true
    } else {
        false
    }
}

/// `x.chmin(v)`・`x.chmax(v)` を呼べるようにするトレイト。大小を比べられる型すべてに実装している。
pub trait ChminChmax: PartialOrd + Sized {
    /// 自分を、`value` の方が小さければ `value` に置き換え、置き換えたかを返す。
    ///
    /// 等しいときや、`NaN` のように比較できないときは変えずに `false` を返す。比較は 1 回だけ行う。
    /// `dp` が `Vec` のとき、`dp[i].chmin(dp[j] + cost)` のように同じ列を読む形はコンパイルできないので、マクロの `chmin!` を使う。
    fn chmin(&mut self, value: Self) -> bool {
        chmin(self, value)
    }

    /// 自分を、`value` の方が大きければ `value` に置き換え、置き換えたかを返す。
    ///
    /// 等しいときや、`NaN` のように比較できないときは変えずに `false` を返す。比較は 1 回だけ行う。
    /// `dp` が `Vec` のとき、`dp[i].chmax(dp[j] + cost)` のように同じ列を読む形はコンパイルできないので、マクロの `chmax!` を使う。
    fn chmax(&mut self, value: Self) -> bool {
        chmax(self, value)
    }
}

impl<T: PartialOrd> ChminChmax for T {}

/// `chmin!(target, value)` は、`target` を、`value` の方が小さければ `value` に置き換え、置き換えたかを返す。
///
/// `chmin!(dp[i], dp[j] + cost)` のように、更新先と同じ配列を `value` で読める。
/// `value`、`target` の順に、各式を 1 回だけ評価する。等しいときや比較できないときは変えずに `false` を返す。比較は 1 回だけ行う。
///
/// ```
/// use competition::chmin;
/// let mut dp = vec![0, 100];
/// assert!(chmin!(dp[1], dp[0] + 5));
/// assert_eq!(dp, [0, 5]);
/// ```
#[macro_export]
macro_rules! chmin {
    ($target:expr, $value:expr $(,)?) => {{
        let __competition_candidate = $value;
        $crate::chmin(&mut $target, __competition_candidate)
    }};
}

/// `chmax!(target, value)` は、`target` を、`value` の方が大きければ `value` に置き換え、置き換えたかを返す。
///
/// `chmax!(dp[i], dp[j] + cost)` のように、更新先と同じ配列を `value` で読める。
/// `value`、`target` の順に、各式を 1 回だけ評価する。等しいときや比較できないときは変えずに `false` を返す。比較は 1 回だけ行う。
///
/// ```
/// use competition::chmax;
/// let mut dp = vec![0, -100];
/// assert!(chmax!(dp[1], dp[0] + 5));
/// assert_eq!(dp, [0, 5]);
/// ```
#[macro_export]
macro_rules! chmax {
    ($target:expr, $value:expr $(,)?) => {{
        let __competition_candidate = $value;
        $crate::chmax(&mut $target, __competition_candidate)
    }};
}
