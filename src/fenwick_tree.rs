use crate::collection;
use crate::{AddAtExt, Additive, ChmaxAtExt, ChminAtExt, Commutative, Group, Max, Min};
use crate::{CollectionTypes, EntriesExt, FoldExt, HasKeyExt, IsEmptyExt, LenExt};
use crate::{LookupExt, SetExt, SwapExt};
use std::ops::{Index, RangeBounds};

/// 可換モノイドの列を更新しながら、接頭辞を O(log n) で集約する Fenwick 木。
///
/// 可換群なら任意の半開区間も集約できる。元の値も保持し、`a[i]` と
/// [`FenwickTree::as_slice`] で読む。長さは構築後に変わらない。構築と記憶領域は O(n)。
/// どの連続する区間の値も表現できること。可換群では、逆元と `set`・`swap` の差分も表現できること。
///
/// ```
/// use competition::{Additive, FenwickTree};
/// let mut a = FenwickTree::new([3_i64, 1, 4], Additive::new());
/// a.set(1, a[1] + 9);
/// assert_eq!(a.prefix_fold(2), 13);
/// assert_eq!(a.fold(1..), 14);
/// ```
///
/// 添字を使った書き換えはできない。
///
/// ```compile_fail,E0594
/// use competition::{Additive, FenwickTree};
/// let mut a = FenwickTree::new([1_i64], Additive::new());
/// a[0] = 2;
/// ```
///
/// ```compile_fail,E0594
/// use competition::{Additive, FenwickTree};
/// let mut a = FenwickTree::new([1_i64], Additive::new());
/// a[0] += 2;
/// ```
///
/// 逆元のないモノイドでは `set` と `fold` を使えない。
///
/// ```compile_fail,E0599
/// use competition::{FenwickTree, Max};
/// let mut a = FenwickTree::new([1_i64], Max::new());
/// a.set(0, 2);
/// ```
///
/// ```compile_fail,E0599
/// use competition::{FenwickTree, Max};
/// let a = FenwickTree::new([1_i64], Max::new());
/// a.fold(..);
/// ```
///
/// 可換と宣言していない演算は使えない。
///
/// ```compile_fail,E0277
/// use competition::{FenwickTree, Multiplicative};
/// let a = FenwickTree::new([1_i64], Multiplicative::new());
/// ```
#[derive(Clone, Debug)]
pub struct FenwickTree<M: Commutative> {
    values: Vec<M::Value>,
    /// 0 始まりの `k - 1` 番目が、末尾が `k` で長さが `k` の最下位ビットの区間。
    nodes: Vec<M::Value>,
    monoid: M,
}

impl<M: Commutative> FenwickTree<M> {
    /// 有限の入力を順に要素にする。時間・空間は O(n)。
    pub fn new(values: impl IntoIterator<Item = M::Value>, monoid: M) -> Self {
        let values: Vec<M::Value> = values.into_iter().collect();
        let identity = monoid.identity();
        let mut nodes: Vec<M::Value> = Vec::with_capacity(values.len());
        for k in 1..=values.len() {
            // 左隣の区間を右から順に合わせ、途中の値も連続する区間の値にする。
            let mut node = monoid.op(&identity, &values[k - 1]);
            for bit in 0..k.trailing_zeros() {
                node = monoid.op(&nodes[k - (1 << bit) - 1], &node);
            }
            nodes.push(node);
        }
        Self {
            values,
            nodes,
            monoid,
        }
    }

    /// 長さ `n` で、全要素が単位元の木を作る。時間・空間は O(n)。
    pub fn with_len(n: usize, monoid: M) -> Self {
        let values: Vec<M::Value> = (0..n).map(|_| monoid.identity()).collect();
        Self::new(values, monoid)
    }

    /// 位置 `i` の値を、現在値と `x` を演算した値にする。O(log n)。
    /// `i >= len()` なら変更せずにパニックする。
    pub fn op_at(&mut self, i: usize, x: M::Value) {
        self.values[i] = self.monoid.op(&self.values[i], &x);
        self.apply(i, &x);
    }

    /// 先頭 `r` 個の集約値を返す。`r == 0` なら単位元。O(log n)。
    /// `r > len()` ならパニックする。
    pub fn prefix_fold(&self, r: usize) -> M::Value {
        assert!(r <= self.len(), "接頭辞の長さが範囲外です");
        let mut result = self.monoid.identity();
        let mut end = 0;
        // 左の節点から順に演算し、途中の値も接頭辞の値にする。
        for bit in (0..usize::BITS - r.leading_zeros()).rev() {
            if r & (1 << bit) != 0 {
                end += 1 << bit;
                result = self.monoid.op(&result, &self.nodes[end - 1]);
            }
        }
        result
    }

    /// 要素数を返す。
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// 要素がなければ `true`。
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// 現在の値を添字の順のスライスとして借用する。O(1)。
    pub fn as_slice(&self) -> &[M::Value] {
        &self.values
    }

    /// 位置 `i` を含む節点に `x` を演算する。
    fn apply(&mut self, i: usize, x: &M::Value) {
        let mut k = i + 1;
        while k <= self.nodes.len() {
            self.nodes[k - 1] = self.monoid.op(&self.nodes[k - 1], x);
            k += 1 << k.trailing_zeros();
        }
    }
}

impl<M: Commutative + Group> FenwickTree<M> {
    /// 位置 `i` の値を `x` にする。O(log n)。`i >= len()` なら変更せずにパニックする。
    pub fn set(&mut self, i: usize, x: M::Value) {
        let delta = self.monoid.op(&self.monoid.inv(&self.values[i]), &x);
        self.apply(i, &delta);
        self.values[i] = x;
    }

    /// 2 位置の値を交換する。O(log n)。どちらかが範囲外なら変更せずにパニックする。
    pub fn swap(&mut self, i: usize, j: usize) {
        assert!(i < self.len() && j < self.len(), "添字が範囲外です");
        if i == j {
            return;
        }
        let delta = self
            .monoid
            .op(&self.monoid.inv(&self.values[i]), &self.values[j]);
        let back = self.monoid.inv(&delta);
        // 両方の位置を含む節点は値が変わらないので、合流するまでだけ更新する。
        // 一方ずつ代入すると、同じ値が 2 か所にある状態であふれる場合がある。
        let (mut a, mut b) = (i + 1, j + 1);
        while a != b && a.min(b) <= self.nodes.len() {
            let (k, x) = if a < b {
                (&mut a, &delta)
            } else {
                (&mut b, &back)
            };
            self.nodes[*k - 1] = self.monoid.op(&self.nodes[*k - 1], x);
            *k += 1 << k.trailing_zeros();
        }
        self.values.swap(i, j);
    }

    /// 区間を集約する。空区間は単位元。O(log n)。
    /// スライスと同様、始点と終点の逆転・範囲外・境界の変換時のあふれでパニックする。
    pub fn fold(&self, range: impl RangeBounds<usize>) -> M::Value {
        let (start, end) = collection::resolve_range(range, self.len());
        let left = self.monoid.inv(&self.prefix_fold(start));
        self.monoid.op(&left, &self.prefix_fold(end))
    }
}

/// 有限の入力から [`FenwickTree`] を作る。[`FenwickTree::new`] と同じ。
pub fn fenwick_tree<M: Commutative>(
    values: impl IntoIterator<Item = M::Value>,
    monoid: M,
) -> FenwickTree<M> {
    FenwickTree::new(values, monoid)
}

/// イテレーターチェーンから [`FenwickTree`] を作る拡張トレイト。
pub trait FenwickTreeExt: Iterator {
    /// イテレーターを消費して木を作る。[`FenwickTree::new`] と同じ。
    fn fenwick_tree<M>(self, monoid: M) -> FenwickTree<M>
    where
        Self: Sized,
        M: Commutative<Value = Self::Item>,
    {
        FenwickTree::new(self, monoid)
    }
}

impl<I: Iterator> FenwickTreeExt for I {}

impl<M: Commutative> Index<usize> for FenwickTree<M> {
    type Output = M::Value;

    /// 現在の値を O(1) で借用する。範囲外ならパニックする。
    fn index(&self, index: usize) -> &M::Value {
        &self.values[index]
    }
}

impl<M: Commutative> CollectionTypes for FenwickTree<M> {
    type Key = usize;
    type Value = M::Value;
}

impl<M: Commutative> LenExt for FenwickTree<M> {
    fn len(&self) -> usize {
        FenwickTree::len(self)
    }
}

impl<M: Commutative> IsEmptyExt for FenwickTree<M> {
    fn is_empty(&self) -> bool {
        FenwickTree::is_empty(self)
    }
}

impl<M: Commutative> HasKeyExt for FenwickTree<M> {
    fn has_key(&self, key: &usize) -> bool {
        *key < self.len()
    }
}

impl<M: Commutative> LookupExt for FenwickTree<M> {
    fn lookup(&self, key: &usize) -> Option<&M::Value> {
        self.values.get(*key)
    }
}

impl<M: Commutative> EntriesExt for FenwickTree<M> {
    type KeyRef<'a>
        = usize
    where
        Self: 'a;

    fn entries(&self) -> impl Iterator<Item = (usize, &M::Value)> {
        self.values.iter().enumerate()
    }
}

impl<M: Commutative + Group> SetExt for FenwickTree<M> {
    fn set(&mut self, key: usize, value: M::Value) {
        FenwickTree::set(self, key, value);
    }
}

impl<M: Commutative + Group> SwapExt for FenwickTree<M> {
    fn swap(&mut self, i: usize, j: usize) {
        FenwickTree::swap(self, i, j);
    }
}

impl<M: Commutative + Group> FoldExt for FenwickTree<M> {
    fn fold(&self, range: impl RangeBounds<usize>) -> M::Value {
        FenwickTree::fold(self, range)
    }
}

impl<T> AddAtExt for FenwickTree<Additive<T>>
where
    Additive<T>: Commutative<Value = T>,
{
    fn add_at(&mut self, key: usize, delta: T) {
        self.op_at(key, delta);
    }
}

impl<T: PartialOrd> ChminAtExt for FenwickTree<Min<T>>
where
    Min<T>: Commutative<Value = T>,
{
    fn chmin_at(&mut self, key: usize, value: T) -> bool {
        let update = value < self.values[key];
        if update {
            self.apply(key, &value);
            self.values[key] = value;
        }
        update
    }
}

impl<T: PartialOrd> ChmaxAtExt for FenwickTree<Max<T>>
where
    Max<T>: Commutative<Value = T>,
{
    fn chmax_at(&mut self, key: usize, value: T) -> bool {
        let update = value > self.values[key];
        if update {
            self.apply(key, &value);
            self.values[key] = value;
        }
        update
    }
}
