use std::ops::Range;

/// 整数の半開区間を二分探索するために必要な演算。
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

/// 半開区間内で最初に `predicate` が真となる値を返す。
///
/// 判定結果は偽から真の順とする。該当する値がない場合は区間の終端を返す。
/// 終端は判定せず、空区間では判定を呼ばない。
/// 区間の長さを `n` とすると判定は O(log(n + 1)) 回、追加メモリは O(1)。
///
/// # パニック
///
/// 区間の始端が終端より大きいときにパニックする。
pub fn first_true<T: BinarySearchInteger>(range: Range<T>, predicate: impl FnMut(T) -> bool) -> T {
    partition_point(range, predicate)
}

/// 半開区間内で最後に `predicate` が真となる値を返す。
///
/// 判定結果は真から偽の順とする。該当する値がない場合は `None` を返す。
/// 終端は判定せず、空区間では判定を呼ばない。
/// 区間の長さを `n` とすると判定は O(log(n + 1)) 回、追加メモリは O(1)。
///
/// # パニック
///
/// 区間の始端が終端より大きいときにパニックする。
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

/// 整数の半開区間に境界探索を追加する拡張トレイト。
pub trait BinarySearchRangeExt {
    /// 区間の端点と判定に使う整数型。
    type Integer: BinarySearchInteger;

    /// 最初に真となる値を返す。前提条件と挙動は [`first_true`] と同じ。
    fn first_true(self, predicate: impl FnMut(Self::Integer) -> bool) -> Self::Integer;

    /// 最後に真となる値を返す。前提条件と挙動は [`last_true`] と同じ。
    fn last_true(self, predicate: impl FnMut(Self::Integer) -> bool) -> Option<Self::Integer>;
}

impl<T: BinarySearchInteger> BinarySearchRangeExt for Range<T> {
    type Integer = T;

    fn first_true(self, predicate: impl FnMut(T) -> bool) -> T {
        first_true(self, predicate)
    }

    fn last_true(self, predicate: impl FnMut(T) -> bool) -> Option<T> {
        last_true(self, predicate)
    }
}
