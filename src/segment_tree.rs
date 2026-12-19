use crate::collection;
use crate::{AddAtExt, Additive, ChmaxAtExt, ChminAtExt, Max, Min, Monoid};
use crate::{CollectionTypes, EntriesExt, FoldExt, HasKeyExt, IsEmptyExt, LenExt};
use crate::{LookupExt, SetExt, SwapExt};
use std::ops::{Index, RangeBounds};

/// 一点を更新しながら、半開区間をモノイドの演算で左から順に集約する木。
///
/// 長さは構築後に変わらない。要素は `a[i]` と [`SegmentTree::as_slice`] で読み、
/// 更新は [`SegmentTree::set`] などで行う。構築と記憶領域は O(n)。
/// 値の型に `Clone` や可換性、逆元は要求しない。節点が持つ区間の値と、
/// 照会の途中で作る値は表現できること。
///
/// ```
/// use competition::{Additive, SegmentTree};
/// let mut a = SegmentTree::new([3_i64, 1, 4], Additive::new());
/// a.set(1, a[1] + 9);
/// assert_eq!(a.fold(1..), 14);
/// assert_eq!(a.as_slice(), [3, 10, 4]);
/// ```
///
/// 添字を使った書き換えはできない。
///
/// ```compile_fail,E0594
/// use competition::{Additive, SegmentTree};
/// let mut a = SegmentTree::new([1_i64], Additive::new());
/// a[0] = 2;
/// ```
///
/// ```compile_fail,E0594
/// use competition::{Additive, SegmentTree};
/// let mut a = SegmentTree::new([1_i64], Additive::new());
/// a[0] += 2;
/// ```
#[derive(Clone, Debug)]
pub struct SegmentTree<M: Monoid> {
    len: usize,
    size: usize,
    nodes: Vec<M::Value>,
    monoid: M,
}

impl<M: Monoid> SegmentTree<M> {
    /// 有限の入力を順に要素にする。時間・空間は O(n)。
    pub fn new(values: impl IntoIterator<Item = M::Value>, monoid: M) -> Self {
        let values: Vec<M::Value> = values.into_iter().collect();
        let len = values.len();
        let size = len.max(1).next_power_of_two();
        let mut nodes = Vec::with_capacity(2 * size);
        nodes.extend((0..size).map(|_| monoid.identity()));
        nodes.extend(values);
        nodes.extend((len..size).map(|_| monoid.identity()));
        let mut tree = Self {
            len,
            size,
            nodes,
            monoid,
        };
        for node in (1..size).rev() {
            tree.pull(node);
        }
        tree
    }

    /// 長さ `n` で、全要素が単位元の木を作る。時間・空間は O(n)。
    pub fn with_len(n: usize, monoid: M) -> Self {
        let values: Vec<M::Value> = (0..n).map(|_| monoid.identity()).collect();
        Self::new(values, monoid)
    }

    /// 位置 `i` の値を `x` にする。O(log n)。`i >= len()` なら変更せずにパニックする。
    pub fn set(&mut self, i: usize, x: M::Value) {
        self.check(i);
        self.nodes[self.size + i] = x;
        self.pull_ancestors(i);
    }

    /// 位置 `i` の値を、現在値を左、`x` を右にして演算した値にする。O(log n)。
    /// `i >= len()` なら変更せずにパニックする。
    pub fn op_at(&mut self, i: usize, x: M::Value) {
        self.check(i);
        let value = self.monoid.op(&self.nodes[self.size + i], &x);
        self.set(i, value);
    }

    /// 2 位置の値を交換する。O(log n)。どちらかが範囲外なら変更せずにパニックする。
    pub fn swap(&mut self, i: usize, j: usize) {
        self.check(i);
        self.check(j);
        if i == j {
            return;
        }
        self.nodes.swap(self.size + i, self.size + j);
        self.pull_ancestors(i);
        self.pull_ancestors(j);
    }

    /// 区間を左から順に集約する。空区間は単位元。O(log n)。
    /// スライスと同様、始点と終点の逆転・範囲外・境界の変換時のあふれでパニックする。
    pub fn fold(&self, range: impl RangeBounds<usize>) -> M::Value {
        let (start, end) = collection::resolve_range(range, self.len);
        let (mut l, mut r) = (start + self.size, end + self.size);
        let mut left = self.monoid.identity();
        let mut right = self.monoid.identity();
        while l < r {
            if l % 2 == 1 {
                left = self.monoid.op(&left, &self.nodes[l]);
                l += 1;
            }
            if r % 2 == 1 {
                r -= 1;
                right = self.monoid.op(&self.nodes[r], &right);
            }
            l /= 2;
            r /= 2;
        }
        self.monoid.op(&left, &right)
    }

    /// 全体の集約値を O(1) で借用する。空の列では単位元。
    pub fn fold_all(&self) -> &M::Value {
        &self.nodes[1]
    }

    /// 要素数を返す。
    pub fn len(&self) -> usize {
        self.len
    }

    /// 要素がなければ `true`。
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 現在の値を添字の順のスライスとして借用する。O(1)。
    pub fn as_slice(&self) -> &[M::Value] {
        &self.nodes[self.size..self.size + self.len]
    }

    fn check(&self, i: usize) {
        assert!(i < self.len, "添字が範囲外です");
    }

    fn pull(&mut self, node: usize) {
        self.nodes[node] = self
            .monoid
            .op(&self.nodes[2 * node], &self.nodes[2 * node + 1]);
    }

    fn pull_ancestors(&mut self, i: usize) {
        let mut node = self.size + i;
        while node > 1 {
            node /= 2;
            self.pull(node);
        }
    }
}

/// 有限の入力から [`SegmentTree`] を作る。[`SegmentTree::new`] と同じ。
pub fn segment_tree<M: Monoid>(
    values: impl IntoIterator<Item = M::Value>,
    monoid: M,
) -> SegmentTree<M> {
    SegmentTree::new(values, monoid)
}

/// イテレーターチェーンから [`SegmentTree`] を作る拡張トレイト。
pub trait SegmentTreeExt: Iterator {
    /// イテレーターを消費して木を作る。[`SegmentTree::new`] と同じ。
    fn segment_tree<M>(self, monoid: M) -> SegmentTree<M>
    where
        Self: Sized,
        M: Monoid<Value = Self::Item>,
    {
        SegmentTree::new(self, monoid)
    }
}

impl<I: Iterator> SegmentTreeExt for I {}

impl<M: Monoid> Index<usize> for SegmentTree<M> {
    type Output = M::Value;

    /// 現在の値を O(1) で借用する。範囲外ならパニックする。
    fn index(&self, index: usize) -> &M::Value {
        &self.as_slice()[index]
    }
}

impl<M: Monoid> CollectionTypes for SegmentTree<M> {
    type Key = usize;
    type Value = M::Value;
}

impl<M: Monoid> LenExt for SegmentTree<M> {
    fn len(&self) -> usize {
        SegmentTree::len(self)
    }
}

impl<M: Monoid> IsEmptyExt for SegmentTree<M> {
    fn is_empty(&self) -> bool {
        SegmentTree::is_empty(self)
    }
}

impl<M: Monoid> HasKeyExt for SegmentTree<M> {
    fn has_key(&self, key: &usize) -> bool {
        *key < self.len
    }
}

impl<M: Monoid> LookupExt for SegmentTree<M> {
    fn lookup(&self, key: &usize) -> Option<&M::Value> {
        self.as_slice().get(*key)
    }
}

impl<M: Monoid> EntriesExt for SegmentTree<M> {
    type KeyRef<'a>
        = usize
    where
        Self: 'a;

    fn entries(&self) -> impl Iterator<Item = (usize, &M::Value)> {
        self.as_slice().iter().enumerate()
    }
}

impl<M: Monoid> SetExt for SegmentTree<M> {
    fn set(&mut self, key: usize, value: M::Value) {
        SegmentTree::set(self, key, value);
    }
}

impl<M: Monoid> SwapExt for SegmentTree<M> {
    fn swap(&mut self, i: usize, j: usize) {
        SegmentTree::swap(self, i, j);
    }
}

impl<M: Monoid> FoldExt for SegmentTree<M> {
    fn fold(&self, range: impl RangeBounds<usize>) -> M::Value {
        SegmentTree::fold(self, range)
    }
}

impl<T> AddAtExt for SegmentTree<Additive<T>>
where
    Additive<T>: Monoid<Value = T>,
{
    fn add_at(&mut self, key: usize, delta: T) {
        self.op_at(key, delta);
    }
}

impl<T: PartialOrd> ChminAtExt for SegmentTree<Min<T>>
where
    Min<T>: Monoid<Value = T>,
{
    fn chmin_at(&mut self, key: usize, value: T) -> bool {
        let update = value < self[key];
        if update {
            self.set(key, value);
        }
        update
    }
}

impl<T: PartialOrd> ChmaxAtExt for SegmentTree<Max<T>>
where
    Max<T>: Monoid<Value = T>,
{
    fn chmax_at(&mut self, key: usize, value: T) -> bool {
        let update = value > self[key];
        if update {
            self.set(key, value);
        }
        update
    }
}
