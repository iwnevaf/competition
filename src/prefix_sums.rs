use crate::{Additive, Group, Monoid, UnsignedToSigned};
use crate::{CollectionTypes, EntriesExt, FoldExt, HasKeyExt, IsEmptyExt, LenExt, LookupExt};
use std::ops::{Add, Bound, Index, RangeBounds};

/// 先頭からの和の列 `[zero, v[0], v[0] + v[1], …]` を返す（`v` は `values` の列）。O(n)。
///
/// 戻り値 `s` は長さ `n + 1` で、`s[k]` は先頭 `k` 個の和。区間 `l..r` の和は `s[r] - s[l]` で求める。
/// `zero` には 0 を渡す。`values` が空なら `[zero]` を返す。すべての `s[k]` が型に収まること。
///
/// ```
/// use competition::prefix_sums;
/// let s = prefix_sums([3, 1, 4], 0);
/// assert_eq!(s, [0, 3, 4, 8]);
/// assert_eq!(s[3] - s[1], 1 + 4);
/// ```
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

/// イテレータから `.prefix_sums(0)` を呼べるようにするトレイト。
pub trait PrefixSumsExt: Iterator {
    /// 先頭からの和の列 `[zero, v[0], v[0] + v[1], …]` を返す（`v` はイテレータが返す値の列）。O(n)。
    ///
    /// `s[k]` は先頭 `k` 個の和で、区間 `l..r` の和は `s[r] - s[l]`。自由関数 [`prefix_sums()`] と同じ。
    ///
    /// ```
    /// use competition::PrefixSumsExt;
    /// assert_eq!((1..=3).map(|x| x * 2).prefix_sums(0), [0, 2, 6, 12]);
    /// ```
    fn prefix_sums(self, zero: Self::Item) -> Vec<Self::Item>
    where
        Self: Sized,
        Self::Item: Clone + Add<Output = Self::Item>,
    {
        prefix_sums(self, zero)
    }
}

impl<I: Iterator> PrefixSumsExt for I {}

/// 更新のない列の、区間の値を演算でまとめた結果を O(1) で求める。
///
/// 列 `a[0], a[1], …, a[n-1]` と、逆元のある演算 `·`（群 `M`）を表す。演算には [`Additive`]（和）か、
/// [`Monoid`] と [`Group`] を実装した自作の型を渡す。可換でなくてもよい。
///
/// | 操作 | 意味 |
/// |---|---|
/// | `PrefixSums::new(values, m)` | 列 `values` から作る |
/// | `PrefixSums::from_unsigned(values)` | 符号なし整数の列から、和の `PrefixSums` を作る |
/// | `a.fold(l..r)` | `a[l] · a[l+1] · … · a[r-1]` を返す |
/// | `a[i]` | 元の値を読む |
/// | `a.as_slice()` | 元の列を返す |
/// | `a.lookup(&i)` | 範囲内なら `Some(&a[i])`、範囲外なら `None`（`use competition::LookupExt;` が必要） |
/// | `a.has_key(&i)` | `i` が範囲内か（`use competition::HasKeyExt;` が必要） |
/// | `a.entries()` | `(i, &a[i])` を順に返す（`use competition::EntriesExt;` が必要） |
///
/// 先頭からの和も計算するので、すべての `a[0] · … · a[k-1]` が値の型で表せること
/// （符号付き整数の和では、型の最小値にもならないこと）。
/// 更新があるなら [`FenwickTree`](crate::FenwickTree)、最小値など逆元のない演算なら
/// [`SegmentTree`](crate::SegmentTree) を使う。
///
/// ```
/// use competition::{Additive, PrefixSums};
/// let a = PrefixSums::new([3_i64, -1, 4], Additive::new());
/// assert_eq!(a.fold(1..3), -1 + 4);
/// assert_eq!(a.fold(2..2), 0);
/// assert_eq!(a[1], -1);
/// ```
#[derive(Clone, Debug)]
pub struct PrefixSums<M: Monoid> {
    values: Vec<M::Value>,
    prefixes: Vec<M::Value>,
    monoid: M,
}

impl<M: Group> PrefixSums<M> {
    /// 列 `values` を `a[0], a[1], …` とし、演算 `monoid` で区間を集約できるようにする。O(n)。
    ///
    /// `values` は有限の列（配列・`Vec`・イテレータなど）で、空でもよい。
    /// `monoid` は逆元のある演算（和なら `Additive::new()`）。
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

    /// 区間 `l..r` の値を左から順に演算した `a[l] · a[l+1] · … · a[r-1]` を返す。O(1)。
    ///
    /// `·` は渡した演算（`Additive` なら `+`）。空の区間では単位元（`Additive` なら 0）を返す。
    /// `..`・`l..`・`..r`・`l..=r` なども渡せる。`l > r` か `r > a.len()` ならパニックする。
    /// `..=usize::MAX` のように、半開区間に直すと添字があふれる範囲でもパニックする。
    /// 区間の値も型で表せること。
    ///
    /// ```
    /// use competition::{Additive, PrefixSums};
    /// let a = PrefixSums::new([3_i64, 1, 4, 1], Additive::new());
    /// assert_eq!(a.fold(1..3), 1 + 4);
    /// ```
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

    /// 列の長さを返す。O(1)。
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// 長さが 0 なら `true` を返す。O(1)。
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// 元の列 `[a[0], a[1], …]` をスライスとして返す。O(1)。
    pub fn as_slice(&self) -> &[M::Value] {
        &self.values
    }
}

impl<S> PrefixSums<Additive<S>>
where
    Additive<S>: Group<Value = S>,
{
    /// 符号なし整数の列を、同じ幅の符号付き整数（`u64` は `i64`、`usize` は `isize` など）に直して、和の `PrefixSums` を作る。O(n)。
    ///
    /// `fold` も符号付き整数で返す。変換先に収まらない要素があればパニックする。
    /// 先頭からの和も変換先に収まること。`u32` は `i32` になるので、和が約 2.1×10⁹ を超えるなら `u64` で渡す。
    ///
    /// ```
    /// use competition::PrefixSums;
    /// let a = PrefixSums::from_unsigned([1_usize, 2, 3]);
    /// assert_eq!(a.fold(..2), 3_isize);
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

    /// 元の値 `a[i]` への参照を返す。`i >= a.len()` ならパニックする。O(1)。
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
    /// `key` が有効な添字（`key < a.len()`）なら `true` を返す。O(1)。
    fn has_key(&self, key: &usize) -> bool {
        self.values.has_key(key)
    }
}

impl<M: Group> LookupExt for PrefixSums<M> {
    /// `key < a.len()` なら元の値の参照 `Some(&a[key])`、範囲外なら `None` を返す。O(1)。
    fn lookup(&self, key: &usize) -> Option<&M::Value> {
        self.values.lookup(key)
    }
}

impl<M: Group> EntriesExt for PrefixSums<M> {
    type KeyRef<'a>
        = usize
    where
        Self: 'a;

    /// 添字と元の値の組 `(0, &a[0]), (1, &a[1]), …` を添字の昇順に返す。全体で O(n)。
    fn entries(&self) -> impl Iterator<Item = (usize, &M::Value)> {
        self.values.entries()
    }
}

impl<M: Group> FoldExt for PrefixSums<M> {
    fn fold(&self, range: impl RangeBounds<usize>) -> M::Value {
        PrefixSums::fold(self, range)
    }
}
