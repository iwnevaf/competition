use std::borrow::Borrow;

/// 値の列に現れる異なる値を、昇順に並べた表。値と順位 `0..len()` を互いに変換する。
///
/// - 作る: [`compress()`]（順位の列も返す）、[`new`](CoordinateCompression::new)（表だけ）
/// - 順位から値: [`value`](CoordinateCompression::value)、[`values`](CoordinateCompression::values)
/// - 値から順位: [`rank`](CoordinateCompression::rank)、[`lower_bound`](CoordinateCompression::lower_bound)、[`upper_bound`](CoordinateCompression::upper_bound)
///
/// `lo` 以上 `hi` 以下の値の順位は `lower_bound(&lo)..upper_bound(&hi)`。
///
/// ```
/// use competition::compress;
/// let (ranks, table) = compress([30, 10, 20, 10]);
/// assert_eq!(ranks, [2, 0, 1, 0]);
/// assert_eq!(table.values(), [10, 20, 30]);
/// assert_eq!(table.rank(&20), Some(1));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoordinateCompression<T> {
    values: Vec<T>,
}

impl<T> Default for CoordinateCompression<T> {
    fn default() -> Self {
        Self { values: Vec::new() }
    }
}

impl<T: Ord> CoordinateCompression<T> {
    /// `values` に現れる異なる値を昇順に並べた表を返す。空の列なら空の表。O(n log n)。
    ///
    /// 大小が等しい値は 1 つにまとめ、最初に現れたものを残す。各要素の順位も欲しいなら [`compress()`] を使う。
    pub fn new(values: impl IntoIterator<Item = T>) -> Self {
        let mut values: Vec<T> = values.into_iter().collect();
        values.sort();
        values.dedup_by(|later, earlier| (*later).cmp(earlier).is_eq());
        Self { values }
    }

    /// 異なる値の個数を返す。順位は 0 以上 `len()` 未満。O(1)。
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// 表が空かを返す。O(1)。
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// 順位が `rank` の値、つまり `rank + 1` 番目に小さい値を返す。`rank >= len()` ならパニックする。O(1)。
    pub fn value(&self, rank: usize) -> &T {
        &self.values[rank]
    }

    /// 異なる値を昇順に並べた列を返す。O(1)。
    pub fn values(&self) -> &[T] {
        &self.values
    }

    /// `value` の順位、つまり表の中で `value` より小さい値の個数を返す。表になければ `None`。O(log len)。
    pub fn rank<Q>(&self, value: &Q) -> Option<usize>
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let rank = self.lower_bound(value);
        self.values
            .get(rank)
            .filter(|found| (*found).borrow() == value)
            .map(|_| rank)
    }

    /// `value` 以上の最小の値の順位を返す。なければ `len()`。表にない値も渡せる。O(log len)。
    pub fn lower_bound<Q>(&self, value: &Q) -> usize
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.values.partition_point(|found| found.borrow() < value)
    }

    /// `value` より大きい最小の値の順位を返す。なければ `len()`。表にない値も渡せる。O(log len)。
    pub fn upper_bound<Q>(&self, value: &Q) -> usize
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.values.partition_point(|found| found.borrow() <= value)
    }
}

impl<T: Ord> FromIterator<T> for CoordinateCompression<T> {
    /// [`CoordinateCompression::new`] と同じ。
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::new(values)
    }
}

/// `values` の各要素の順位の列と、順位の表の組を返す。O(n log n)。
///
/// 順位は、`values` に現れる異なる値を昇順に並べたときの位置（0 始まり）。返す `(ranks, table)` は
/// `table.value(ranks[i]) == values[i]` を満たす。同じ値を区別したいときは `(値, 番号)` の組にして渡す。
///
/// ```
/// use competition::compress;
/// let (ranks, table) = compress([30, 10, 20, 10]);
/// assert_eq!(ranks, [2, 0, 1, 0]);
/// assert_eq!(table.len(), 3);
/// ```
pub fn compress<T: Ord>(
    values: impl IntoIterator<Item = T>,
) -> (Vec<usize>, CoordinateCompression<T>) {
    let values: Vec<T> = values.into_iter().collect();
    // 同じ値の中では入力の添字の昇順に並び、先頭が最初の要素になる。
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|&i, &j| values[i].cmp(&values[j]));

    let mut ranks = vec![0; values.len()];
    let mut firsts: Vec<usize> = Vec::new();
    for &index in &order {
        if firsts
            .last()
            .is_none_or(|&first| values[first].cmp(&values[index]).is_ne())
        {
            firsts.push(index);
        }
        ranks[index] = firsts.len() - 1;
    }

    let mut slots: Vec<Option<T>> = values.into_iter().map(Some).collect();
    let table = firsts
        .into_iter()
        .map(|index| slots[index].take().expect("各先頭の要素は一度だけ取り出す"))
        .collect();
    (ranks, CoordinateCompression { values: table })
}

/// イテレータから `.compress()` を呼べるようにするトレイト。
pub trait CoordinateCompressionExt: Iterator {
    /// 各要素の順位の列と、順位の表の組を返す。O(n log n)。
    ///
    /// 順位は、異なる値を昇順に並べたときの位置（0 始まり）。`[30, 10, 20, 10]` の順位は `[2, 0, 1, 0]`。
    fn compress(self) -> (Vec<usize>, CoordinateCompression<Self::Item>)
    where
        Self: Sized,
        Self::Item: Ord,
    {
        compress(self)
    }
}

impl<I: Iterator> CoordinateCompressionExt for I {}
