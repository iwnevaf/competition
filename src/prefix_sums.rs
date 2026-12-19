use crate::{Additive, Group, Monoid, UnsignedToSigned};
use crate::{CollectionTypes, EntriesExt, FoldExt, HasKeyExt, IsEmptyExt, LenExt, LookupExt};
use std::ops::{Add, Bound, Index, RangeBounds};

/// `values` の累積和を先頭から順に返す。
///
/// `values` は有限とし、`zero` には加法単位元を渡す。戻り値の先頭は `zero` で、
/// `k` 番目の要素は先頭 `k` 個の和を表す。空入力の結果は `[zero]`。
/// 加算とオーバーフロー時の挙動は `T` の [`Add`] に従う。
///
/// `n` 個の要素を一度走査し、それぞれに対して複製と加算を 1 回ずつ行う。
/// これらが定数時間なら、時間計算量と結果の要素数は `O(n)`。
pub fn prefix_sums<T>(values: impl IntoIterator<Item = T>, zero: T) -> Vec<T>
where
    T: Clone + Add<Output = T>,
{
    let mut sums = vec![zero];
    for value in values {
        let sum = sums[sums.len() - 1].clone() + value;
        sums.push(sum);
    }
    sums
}

/// イテレーターチェーンから累積和を作るための拡張トレイト。
pub trait PrefixSumsExt: Iterator {
    /// イテレーターを消費して、`zero` から始まる累積和を返す。
    ///
    /// 入力の前提条件、加算の挙動、計算量は自由関数 [`prefix_sums()`] と同じ。
    fn prefix_sums(self, zero: Self::Item) -> Vec<Self::Item>
    where
        Self: Sized,
        Self::Item: Clone + Add<Output = Self::Item>,
    {
        prefix_sums(self, zero)
    }
}

impl<I: Iterator> PrefixSumsExt for I {}

/// 群の演算で、更新のない列を区間集約する。元の値と累積値を保持する。
///
/// ```
/// use competition::{Additive, PrefixSums};
/// let a = PrefixSums::new([3_i64, -1, 4], Additive::new());
/// assert_eq!(a[1], -1);
/// assert_eq!(a.fold(1..), 3);
/// assert_eq!(a.fold(2..2), 0);
/// assert_eq!(a.len(), 3);
/// assert!(!a.is_empty());
/// ```
///
/// 添字での代入や `set` による更新はできない。
///
/// ```compile_fail,E0594
/// use competition::{Additive, PrefixSums};
/// let mut a = PrefixSums::new([1_i64], Additive::new());
/// a[0] = 2;
/// ```
///
/// ```
/// use competition::{Additive, PrefixSums, SetExt};
/// let a = PrefixSums::new([1_i64], Additive::new());
/// let mut values = a.as_slice().to_vec();
/// values.set(0, 2);
/// assert_eq!(a[0], 1);
/// ```
///
/// ```compile_fail,E0599
/// use competition::{Additive, PrefixSums, SetExt};
/// let mut a = PrefixSums::new([1_i64], Additive::new());
/// a.set(0, 2);
/// ```
#[derive(Clone, Debug)]
pub struct PrefixSums<M: Monoid> {
    values: Vec<M::Value>,
    prefixes: Vec<M::Value>,
    monoid: M,
}

impl<M: Group> PrefixSums<M> {
    /// 有限の入力を順に受け取り、単位元 1 回と演算 n 回で構築する。時間・空間は O(n)。
    /// 符号付き整数の加法では、累積値は型の範囲内かつ最小値以外とする。
    pub fn new(values: impl IntoIterator<Item = M::Value>, monoid: M) -> Self {
        let iter = values.into_iter();
        let lower = iter.size_hint().0;
        let mut values = Vec::with_capacity(lower);
        let mut prefixes =
            Vec::with_capacity(lower.checked_add(1).expect("累積値の個数が多すぎます"));
        prefixes.push(monoid.identity());
        for value in iter {
            prefixes.push(monoid.op(prefixes.last().unwrap(), &value));
            values.push(value);
        }
        Self {
            values,
            prefixes,
            monoid,
        }
    }

    /// 区間を左から順に集約する。空区間は単位元。逆元と演算を各 1 回使い O(1)。
    /// 符号付き整数の加法では区間和が型に収まること。
    /// スライスと同様、始点と終点の逆転・範囲外・境界の変換時のあふれでパニックする。
    pub fn fold(&self, range: impl RangeBounds<usize>) -> M::Value {
        let start = match range.start_bound() {
            Bound::Included(&i) => i,
            Bound::Excluded(&i) => i.checked_add(1).expect("区間の始点が大きすぎます"),
            Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            Bound::Included(&i) => i.checked_add(1).expect("区間の終点が大きすぎます"),
            Bound::Excluded(&i) => i,
            Bound::Unbounded => self.len(),
        };
        assert!(start <= end && end <= self.len(), "不正な区間です");
        self.monoid
            .op(&self.monoid.inv(&self.prefixes[start]), &self.prefixes[end])
    }

    /// 元の列の長さを O(1) で返す。
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// 元の列が空かを O(1) で返す。
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// 入力順の元の値をスライスとして借用する。O(1)。
    pub fn as_slice(&self) -> &[M::Value] {
        &self.values
    }
}

impl<S> PrefixSums<Additive<S>>
where
    Additive<S>: Group<Value = S>,
{
    /// 符号なし整数を同じ幅の符号付き整数に変換し、加法の累積和を O(n) で作る。
    /// 変換できない要素を読むとパニックする。途中の累積値も変換先に収まること。
    ///
    /// ```
    /// use competition::PrefixSums;
    /// let a = PrefixSums::from_unsigned([1_usize, 2, 3]);
    /// assert_eq!(a.fold(..=1), 3_isize);
    /// ```
    pub fn from_unsigned<T>(values: impl IntoIterator<Item = T>) -> Self
    where
        T: UnsignedToSigned<Signed = S>,
    {
        Self::new(
            values.into_iter().map(UnsignedToSigned::to_signed),
            Additive::new(),
        )
    }
}

impl<M: Group> Index<usize> for PrefixSums<M> {
    type Output = M::Value;

    /// 元の値を O(1) で借用する。範囲外ならパニックする。
    fn index(&self, index: usize) -> &Self::Output {
        &self.values[index]
    }
}

impl<M: Group> CollectionTypes for PrefixSums<M> {
    type Key = usize;
    type Value = M::Value;
}

impl<M: Group> LenExt for PrefixSums<M> {
    fn len(&self) -> usize {
        PrefixSums::len(self)
    }
}

impl<M: Group> IsEmptyExt for PrefixSums<M> {
    fn is_empty(&self) -> bool {
        PrefixSums::is_empty(self)
    }
}

impl<M: Group> HasKeyExt for PrefixSums<M> {
    fn has_key(&self, key: &usize) -> bool {
        self.values.has_key(key)
    }
}

impl<M: Group> LookupExt for PrefixSums<M> {
    fn lookup(&self, key: &usize) -> Option<&M::Value> {
        self.values.lookup(key)
    }
}

impl<M: Group> EntriesExt for PrefixSums<M> {
    type KeyRef<'a>
        = usize
    where
        Self: 'a;

    fn entries(&self) -> impl Iterator<Item = (usize, &M::Value)> {
        self.values.entries()
    }
}

impl<M: Group> FoldExt for PrefixSums<M> {
    fn fold(&self, range: impl RangeBounds<usize>) -> M::Value {
        PrefixSums::fold(self, range)
    }
}
