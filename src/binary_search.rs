use std::ops::Range;

/// [`first_true`]・[`last_true`] で探せる整数の型。組み込みの整数型すべてに実装している。
pub trait BinarySearchInteger: Copy + Ord {
    /// `self < upper` のとき、数学上の `floor((self + upper) / 2)` を返す。
    fn midpoint_floor(self, upper: Self) -> Self;

    /// `self + 1` が表現可能であることを前提に、その値を返す。
    fn successor(self) -> Self;
}

macro_rules! impl_binary_search_integer {
    ($($integer:ty),* $(,)?) => {
        $(
            impl BinarySearchInteger for $integer {
                fn midpoint_floor(self, upper: Self) -> Self {
                    (self & upper) + ((self ^ upper) >> 1)
                }

                fn successor(self) -> Self {
                    self + 1
                }
            }
        )*
    };
}

impl_binary_search_integer!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

/// `range` の中で `predicate` が初めて真になる値を返す。なければ範囲の終端を返す。
///
/// `predicate` は、範囲の中で偽から真へ一度だけ切り替わる（全部が偽、全部が真でもよい）こと。
/// 終端は判定しない。空の範囲では判定を呼ばずに終端を返す。始端が終端より大きければパニックする。
/// 判定は O(log(n + 1)) 回（`n` は範囲の長さ）。
///
/// ```
/// use competition::first_true;
/// let a = [2, 5, 7, 11];
/// assert_eq!(first_true(0..a.len(), |i| a[i] >= 5), 1); // 5 以上の最初の位置
/// assert_eq!(first_true(0..a.len(), |i| a[i] >= 12), 4); // なければ終端
/// ```
pub fn first_true<T: BinarySearchInteger>(range: Range<T>, predicate: impl FnMut(T) -> bool) -> T {
    partition_point(range, predicate)
}

/// `range` の中で `predicate` が最後に真になる値を `Some` で返す。なければ `None` を返す。
///
/// `predicate` は、範囲の中で真から偽へ一度だけ切り替わる（全部が真、全部が偽でもよい）こと。
/// 終端は判定しない。空の範囲では判定を呼ばずに `None` を返す。始端が終端より大きければパニックする。
/// 判定は O(log(n + 1)) 回（`n` は範囲の長さ）。
///
/// ```
/// use competition::last_true;
/// assert_eq!(last_true(0..100, |x| x * x <= 20), Some(4)); // 4 * 4 <= 20 < 5 * 5
/// assert_eq!(last_true(0..100, |x| x < 0), None);
/// ```
pub fn last_true<T: BinarySearchInteger>(
    range: Range<T>,
    mut predicate: impl FnMut(T) -> bool,
) -> Option<T> {
    let mut last = None;
    partition_point(range, |mid| {
        let matches = predicate(mid);
        if matches {
            last = Some(mid);
        }
        !matches
    });
    last
}

fn partition_point<T: BinarySearchInteger>(
    range: Range<T>,
    mut is_right: impl FnMut(T) -> bool,
) -> T {
    let (mut lo, mut hi) = (range.start, range.end);
    assert!(lo <= hi, "range start must not exceed range end");

    while lo < hi {
        let mid = lo.midpoint_floor(hi);
        if is_right(mid) {
            hi = mid;
        } else {
            lo = mid.successor();
        }
    }
    lo
}

/// 整数の範囲から `(l..r).first_true(p)`・`(l..r).last_true(p)` を呼べるようにするトレイト。
pub trait BinarySearchRangeExt {
    /// 区間の端点と判定に使う整数型。
    type Integer: BinarySearchInteger;

    /// この範囲の中で `predicate` が初めて真になる値を返す。なければ範囲の終端を返す。
    ///
    /// `predicate` は、範囲の中で偽から真へ一度だけ切り替わる（全部が偽、全部が真でもよい）こと。
    /// 終端は判定しない。空の範囲では判定を呼ばずに終端を返す。始端が終端より大きければパニックする。
    /// 判定は O(log(n + 1)) 回（`n` は範囲の長さ）。
    ///
    /// ```
    /// use competition::BinarySearchRangeExt;
    /// let a = [2, 5, 7, 11];
    /// assert_eq!((0..a.len()).first_true(|i| a[i] >= 5), 1); // 5 以上の最初の位置
    /// assert_eq!((0..a.len()).first_true(|i| a[i] >= 12), 4); // なければ終端
    /// ```
    fn first_true(self, predicate: impl FnMut(Self::Integer) -> bool) -> Self::Integer;

    /// この範囲の中で `predicate` が最後に真になる値を `Some` で返す。なければ `None` を返す。
    ///
    /// `predicate` は、範囲の中で真から偽へ一度だけ切り替わる（全部が真、全部が偽でもよい）こと。
    /// 終端は判定しない。空の範囲では判定を呼ばずに `None` を返す。始端が終端より大きければパニックする。
    /// 判定は O(log(n + 1)) 回（`n` は範囲の長さ）。
    ///
    /// ```
    /// use competition::BinarySearchRangeExt;
    /// assert_eq!((0..100).last_true(|x| x * x <= 20), Some(4)); // 4 * 4 <= 20 < 5 * 5
    /// assert_eq!((0..100).last_true(|x| x < 0), None);
    /// ```
    fn last_true(self, predicate: impl FnMut(Self::Integer) -> bool) -> Option<Self::Integer>;
}

impl<T: BinarySearchInteger> BinarySearchRangeExt for Range<T> {
    type Integer = T;

    /// 範囲 `l..r` の中で `predicate` が初めて真になる値を返す。なければ `r`。
    ///
    /// 範囲の中で偽から真へ一度だけ切り替わる（全部が偽、全部が真でもよい）こと。`l > r` ならパニックする。
    /// 判定は O(log(r - l + 1)) 回。
    fn first_true(self, predicate: impl FnMut(T) -> bool) -> T {
        first_true(self, predicate)
    }

    /// 範囲 `l..r` の中で `predicate` が最後に真になる値を `Some` で返す。なければ `None`。
    ///
    /// 範囲の中で真から偽へ一度だけ切り替わる（全部が真、全部が偽でもよい）こと。`l > r` ならパニックする。
    /// 判定は O(log(r - l + 1)) 回。
    fn last_true(self, predicate: impl FnMut(T) -> bool) -> Option<T> {
        last_true(self, predicate)
    }
}
