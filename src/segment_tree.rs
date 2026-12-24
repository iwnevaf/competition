use crate::collection;
use crate::{AddAtExt, Additive, ChmaxAtExt, ChminAtExt, Max, Min, Monoid};
use crate::{CollectionTypes, EntriesExt, FoldExt, HasKeyExt, IsEmptyExt, LenExt};
use crate::{LookupExt, SetExt, SwapExt};
use std::ops::{Index, RangeBounds};

/// 列の要素を更新しながら、区間の値を演算で左から順にまとめた結果を O(log n) で求める木。
///
/// 長さ `n` の列 `a[0], a[1], …, a[n-1]` と、演算 `·`・単位元 `e` の組（モノイド `M`）を表す。
/// 演算には [`Additive`]（和）・[`Min`]（最小値）・[`Max`]（最大値）か、[`Monoid`] を実装した
/// 自作の型を渡す。演算は結合則を満たせばよく、可換でなくてもよい。
///
/// | 操作 | 意味 |
/// |---|---|
/// | `SegmentTree::new(values, m)` | 列 `values` から作る |
/// | `iter.segment_tree(m)` | イテレータから作る（`use competition::SegmentTreeExt;` が必要） |
/// | `SegmentTree::with_len(n, m)` | 長さ `n` で、全要素が `e` の木を作る |
/// | `a.set(i, x)` | `a[i] ← x` |
/// | `a.op_at(i, x)` | `a[i] ← a[i] · x` |
/// | `a.add_at(i, x)` | `a[i] ← a[i] + x`（`Additive` のとき。`use competition::AddAtExt;` が必要） |
/// | `a.chmin_at(i, x)` | `a[i] ← min(a[i], x)`（`Min` のとき。`use competition::ChminAtExt;` が必要） |
/// | `a.chmax_at(i, x)` | `a[i] ← max(a[i], x)`（`Max` のとき。`use competition::ChmaxAtExt;` が必要） |
/// | `a.fold(l..r)` | `a[l] · a[l+1] · … · a[r-1]` を返す |
/// | `a[i]` | 現在の値を読む |
/// | `a.lookup(&i)` | 範囲内なら `Some(&a[i])`、範囲外なら `None`（`use competition::LookupExt;` が必要） |
/// | `a.has_key(&i)` | `i` が範囲内か（`use competition::HasKeyExt;` が必要） |
/// | `a.entries()` | `(i, &a[i])` を順に返す（`use competition::EntriesExt;` が必要） |
///
/// 添字は 0 始まりで、長さは構築後に変わらない。計算量は、演算を O(1) とした場合の値。
/// 構築と更新では、照会しない区間の値も計算する。連続するどの区間の値も、値の型で表せること。
///
/// ```
/// use competition::{AddAtExt, Additive, SegmentTree};
/// let mut a = SegmentTree::new([3_i64, 1, 4], Additive::new());
/// assert_eq!(a.fold(0..2), 3 + 1);
/// a.set(1, 10);
/// a.add_at(2, 5);
/// assert_eq!(a.fold(1..), 10 + 9);
/// assert_eq!(a.as_slice(), [3, 10, 9]);
/// ```
///
/// `a[i] = x` や `a[i] += x` とは書けない。現在の値から計算して代入するときは
/// `a.set(i, f(&a[i]))` と書く。
#[derive(Clone, Debug)]
pub struct SegmentTree<M: Monoid> {
    len: usize,
    size: usize,
    nodes: Vec<M::Value>,
    monoid: M,
}

impl<M: Monoid> SegmentTree<M> {
    /// 列 `values` を順に `a[0], a[1], …` とする木を作る。O(n)。
    ///
    /// `values` は有限の列（配列・`Vec`・イテレータなど）で、空でもよい。
    /// 1 回だけ先頭から読む。`monoid` は演算を表す値。
    ///
    /// ```
    /// use competition::{Min, SegmentTree};
    /// let a = SegmentTree::new(vec![5, 2, 8], Min::new());
    /// assert_eq!(a.fold(..), 2);
    /// ```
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

    /// 長さ `n` で、全要素が演算の単位元（`Additive` なら 0）の木を作る。O(n)。
    ///
    /// ```
    /// use competition::{Additive, SegmentTree};
    /// let a = SegmentTree::with_len(3, Additive::<i64>::new());
    /// assert_eq!(a.as_slice(), [0, 0, 0]);
    /// ```
    pub fn with_len(n: usize, monoid: M) -> Self {
        let values: Vec<M::Value> = (0..n).map(|_| monoid.identity()).collect();
        Self::new(values, monoid)
    }

    /// `a[i] ← x`。位置 `i` の値を `x` に置き換える。
    ///
    /// `i >= a.len()` なら、何も変更せずにパニックする。O(log n)。
    pub fn set(&mut self, i: usize, x: M::Value) {
        self.check(i);
        self.nodes[self.size + i] = x;
        self.pull_ancestors(i);
    }

    /// `a[i] ← a[i] · x`。`·` は木に渡した演算（`Additive` なら `+`、`Min` なら `min`）。
    ///
    /// `i >= a.len()` なら、何も変更せずにパニックする。O(log n)。
    ///
    /// ```
    /// use competition::{Max, SegmentTree};
    /// let mut a = SegmentTree::new([3, 1, 4], Max::new());
    /// a.op_at(1, 7);
    /// assert_eq!(a[1], 7); // max(1, 7)
    /// ```
    pub fn op_at(&mut self, i: usize, x: M::Value) {
        self.check(i);
        let value = self.monoid.op(&self.nodes[self.size + i], &x);
        self.set(i, value);
    }

    /// `a[i]` と `a[j]` の値を交換する。`i == j` なら何もしない。
    ///
    /// `i` か `j` が `a.len()` 以上なら、何も変更せずにパニックする。O(log n)。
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

    /// 区間 `[l, r)` の値を左から順に演算した `a[l] · a[l+1] · … · a[r-1]` を返す。
    ///
    /// `·` は木に渡した演算（`Additive` なら `+`、`Min` なら `min`）。
    /// `a.fold(l..r)` のほか、`..`・`l..`・`..r`・`l..=r` などの範囲を渡せる。
    /// 空の区間（`l == r`）では単位元（`Additive` なら 0、`Min` なら型の最大値、`Max` なら型の最小値）を返す。
    /// `l > r` か `r > a.len()` ならパニックする。`..=usize::MAX` のように、
    /// 半開区間に直すと添字があふれる範囲でもパニックする。O(log n)。
    ///
    /// ```
    /// use competition::{Additive, SegmentTree};
    /// let a = SegmentTree::new([3_i64, 1, 4, 1], Additive::new());
    /// assert_eq!(a.fold(1..3), 1 + 4);
    /// assert_eq!(a.fold(2..2), 0);
    /// ```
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

    /// 列の全体を左から順に演算した値への参照を返す。O(1)。
    ///
    /// 値は `a.fold(..)` と同じ。空の列では演算の単位元（`Additive` なら 0）。
    pub fn fold_all(&self) -> &M::Value {
        &self.nodes[1]
    }

    /// 列の長さを返す。O(1)。
    pub fn len(&self) -> usize {
        self.len
    }

    /// 長さが 0 なら `true` を返す。O(1)。
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 現在の列 `[a[0], a[1], …]` をスライスとして返す。O(1)。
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

/// 列 `values` を順に `a[0], a[1], …` とする木を作る。O(n)。[`SegmentTree::new`] と同じ。
///
/// ```
/// use competition::{Additive, segment_tree};
/// let a = segment_tree([3_i64, 1, 4], Additive::new());
/// assert_eq!(a.fold(..), 8);
/// ```
pub fn segment_tree<M: Monoid>(
    values: impl IntoIterator<Item = M::Value>,
    monoid: M,
) -> SegmentTree<M> {
    SegmentTree::new(values, monoid)
}

/// イテレータから [`SegmentTree`] を作る `values.segment_tree(m)` を使えるようにするトレイト。
pub trait SegmentTreeExt: Iterator {
    /// イテレータが返す値を順に `a[0], a[1], …` とする木を作る。O(n)。[`SegmentTree::new`] と同じ。
    ///
    /// ```
    /// use competition::{Additive, SegmentTreeExt};
    /// let a = (1..=4_i64).map(|x| x * x).segment_tree(Additive::new());
    /// assert_eq!(a.fold(..2), 1 + 4);
    /// ```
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

    /// `a[i]` の現在の値への参照を返す。`i >= a.len()` ならパニックする。O(1)。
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
    /// `key` が有効な添字（`key < a.len()`）なら `true` を返す。O(1)。
    fn has_key(&self, key: &usize) -> bool {
        *key < self.len
    }
}

impl<M: Monoid> LookupExt for SegmentTree<M> {
    /// `key < a.len()` なら `Some(&a[key])`、範囲外なら `None` を返す。O(1)。
    fn lookup(&self, key: &usize) -> Option<&M::Value> {
        self.as_slice().get(*key)
    }
}

impl<M: Monoid> EntriesExt for SegmentTree<M> {
    type KeyRef<'a>
        = usize
    where
        Self: 'a;

    /// 添字と値の組 `(0, &a[0]), (1, &a[1]), …` を添字の昇順に返す。全体で O(n)。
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
    /// `a[i] ← a[i] + x`。位置 `i` の値に `x` を加える。
    ///
    /// `i >= a.len()` なら、何も変更せずにパニックする。O(log n)。
    fn add_at(&mut self, i: usize, x: T) {
        self.op_at(i, x);
    }
}

impl<T: PartialOrd> ChminAtExt for SegmentTree<Min<T>>
where
    Min<T>: Monoid<Value = T>,
{
    /// `x < a[i]` のときだけ `a[i] ← x` とする。
    ///
    /// 置き換えたら `true`、そうでなければ `false` を返す。
    /// `i >= a.len()` なら、何も変更せずにパニックする。O(log n)。
    fn chmin_at(&mut self, i: usize, x: T) -> bool {
        let update = x < self[i];
        if update {
            self.set(i, x);
        }
        update
    }
}

impl<T: PartialOrd> ChmaxAtExt for SegmentTree<Max<T>>
where
    Max<T>: Monoid<Value = T>,
{
    /// `x > a[i]` のときだけ `a[i] ← x` とする。
    ///
    /// 置き換えたら `true`、そうでなければ `false` を返す。
    /// `i >= a.len()` なら、何も変更せずにパニックする。O(log n)。
    fn chmax_at(&mut self, i: usize, x: T) -> bool {
        let update = x > self[i];
        if update {
            self.set(i, x);
        }
        update
    }
}
