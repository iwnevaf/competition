/// 小さい方を返す。同値のときは左の引数 `a` を返す。
/// `std::cmp::min` と同じ。
///
/// ```
/// use competition::*;
/// assert_eq!(min(3, 5), 3);
/// ```
pub fn min<T: Ord>(a: T, b: T) -> T {
    std::cmp::min(a, b)
}

/// 大きい方を返す。同値のときは右の引数 `b` を返す。
/// `std::cmp::max` と同じ。
///
/// ```
/// use competition::*;
/// assert_eq!(max(3, 5), 5);
/// ```
pub fn max<T: Ord>(a: T, b: T) -> T {
    std::cmp::max(a, b)
}
