use std::borrow::Borrow;

/// 昇順・重複なしに並べた値の表。値と順位 `0..len()` を対応づける。
///
/// 同じ値（`Ord` で等しい要素）は 1 つにまとめる。同じ値を区別したいときは、
/// 利用側で入力を `(値, id)` の組にしてから作る。保持するメモリは異なる値の個数 `k` に対して `O(k)`。
///
/// 値の閉区間 `[lo, hi]` に入る順位は `lower_bound(&lo)..upper_bound(&hi)`。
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
    /// `values` から表を作る。
    ///
    /// `values` は有限とする。`Ord` で等しい要素が複数あるときは、入力で最初のものを残す。
    /// 空入力は空の表。`n` 個の入力に対して時間 `O(n log n)`、一時メモリ `O(n)`。
    pub fn new(values: impl IntoIterator<Item = T>) -> Self {
        let mut values: Vec<T> = values.into_iter().collect();
        values.sort();
        values.dedup_by(|later, earlier| (*later).cmp(earlier).is_eq());
        Self { values }
    }

    /// 異なる値の個数 `k` を返す。順位は `0..len()`。
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// 表が空なら `true`。
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// 順位 `rank` の値を返す。時間計算量は `O(1)`。
    ///
    /// # パニック
    ///
    /// `rank >= len()` ならパニックする。
    pub fn value(&self, rank: usize) -> &T {
        &self.values[rank]
    }

    /// 昇順・重複なしの値の列を返す。
    pub fn values(&self) -> &[T] {
        &self.values
    }

    /// `value` の順位を返す。表に含まれなければ `None`。時間計算量は `O(log k)`。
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

    /// `value` 以上の値のうち最小の順位を返す。無ければ `len()`。
    ///
    /// 表に含まれない `value` にも使える。二分探索の
    /// `first_true(0..len(), |i| *value(i) >= x)` と同じ結果になる。時間計算量は `O(log k)`。
    pub fn lower_bound<Q>(&self, value: &Q) -> usize
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.values.partition_point(|found| found.borrow() < value)
    }

    /// `value` より大きい値のうち最小の順位を返す。無ければ `len()`。
    ///
    /// 表に含まれない `value` にも使える。二分探索の
    /// `first_true(0..len(), |i| *value(i) > x)` と同じ結果になる。時間計算量は `O(log k)`。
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

/// `values` の各要素の順位と、順位の表を返す。
///
/// 戻り値の `ranks` は入力と同じ長さで、`ranks[i]` は `i` 番目の要素の順位。
/// 表の `value(ranks[i])` は `i` 番目の要素と `Ord` で等しい。表は
/// [`CoordinateCompression::new`] で作ったものと同じ。`T: Clone` は要らない。
///
/// `values` は有限とする。`n` 個の入力に対して時間 `O(n log n)`、一時メモリ `O(n)`。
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

/// イテレーターチェーンから座標圧縮するための拡張トレイト。
pub trait CoordinateCompressionExt: Iterator {
    /// イテレーターを消費して、各要素の順位と順位の表を返す。
    ///
    /// 前提条件と計算量は自由関数 [`compress()`] と同じ。
    fn compress(self) -> (Vec<usize>, CoordinateCompression<Self::Item>)
    where
        Self: Sized,
        Self::Item: Ord,
    {
        compress(self)
    }
}

impl<I: Iterator> CoordinateCompressionExt for I {}
