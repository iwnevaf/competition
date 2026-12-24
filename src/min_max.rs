/// `a` と `b` の小さい方を返す。大小が等しければ `a` を返す。比較は 1 回だけ行う。
///
/// `f64` は渡せないので、`x.min(y)` を使う。
///
/// ```
/// use competition::*;
/// assert_eq!(min(3, 5), 3);
/// ```
pub fn min<T: Ord>(a: T, b: T) -> T {
    std::cmp::min(a, b)
}

/// `a` と `b` の大きい方を返す。大小が等しければ `b` を返す。比較は 1 回だけ行う。
///
/// `f64` は渡せないので、`x.max(y)` を使う。
///
/// ```
/// use competition::*;
/// assert_eq!(max(3, 5), 5);
/// ```
pub fn max<T: Ord>(a: T, b: T) -> T {
    std::cmp::max(a, b)
}
