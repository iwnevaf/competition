use crate::collection;
use crate::{AddAtExt, Additive, ChmaxAtExt, ChminAtExt, Commutative, Group, Max, Min};
use crate::{CollectionTypes, EntriesExt, FoldExt, HasKeyExt, IsEmptyExt, LenExt};
use crate::{LookupExt, SetExt, SwapExt};
use std::ops::{Index, RangeBounds};

/// 列の要素を更新しながら、先頭からの区間の値を演算でまとめた結果を O(log n) で求める木。
///
/// 長さ `n` の列 `a[0], a[1], …, a[n-1]` と、可換な演算 `·`（可換モノイド `M`）を表す。演算には
/// [`Additive`]（和）・[`Min`]・[`Max`] か、[`Monoid`](crate::Monoid) と [`Commutative`] を実装した自作の型を渡す。
///
/// | 操作 | 意味 |
/// |---|---|
/// | `FenwickTree::new(values, m)` | 列 `values` から作る |
/// | `iter.fenwick_tree(m)` | イテレータから作る（`use competition::FenwickTreeExt;` が必要） |
/// | `FenwickTree::with_len(n, m)` | 長さ `n` で、全要素が単位元の木を作る |
/// | `a.op_at(i, x)` | `a[i] ← a[i] · x` |
/// | `a.add_at(i, x)` | `a[i] ← a[i] + x`（`Additive` のとき。`use competition::AddAtExt;` が必要） |
/// | `a.chmin_at(i, x)` | `a[i] ← min(a[i], x)`（`Min` のとき。`use competition::ChminAtExt;` が必要） |
/// | `a.chmax_at(i, x)` | `a[i] ← max(a[i], x)`（`Max` のとき。`use competition::ChmaxAtExt;` が必要） |
/// | `a.set(i, x)`・`a.swap(i, j)` | 代入・交換（演算に逆元があるとき） |
/// | `a.prefix_fold(r)` | 先頭 `r` 個の `a[0] · … · a[r-1]` を返す |
/// | `a.fold(l..r)` | `a[l] · … · a[r-1]` を返す（演算に逆元があるとき） |
/// | `a[i]` | 現在の値を読む |
///
/// 符号付き整数の和には逆元があり、符号なし整数の和と `Min`・`Max` にはない。逆元のない演算で
/// 任意の区間を集約するなら [`SegmentTree`](crate::SegmentTree) を使う。
///
/// 長さは構築後に変わらない。連続するどの区間の値も、`set`・`swap` での値の差も、値の型で表せること。
/// 符号付き整数の和で `fold`・`set`・`swap` を使うなら、どの区間の値も型の最小値にならないこと。
///
/// ```
/// use competition::{AddAtExt, Additive, FenwickTree};
/// let mut a = FenwickTree::new([3_i64, 1, 4], Additive::new());
/// a.add_at(1, 9);
/// assert_eq!(a.prefix_fold(2), 3 + 10);
/// assert_eq!(a.fold(1..), 10 + 4);
/// ```
///
/// `a[i] = x` や `a[i] += x` とは書けない。
#[derive(Clone, Debug)]
pub struct FenwickTree<M: Commutative> {
    values: Vec<M::Value>,
    /// 0 始まりの `k - 1` 番目が、末尾が `k` で長さが `k` の最下位ビットの区間。
    nodes: Vec<M::Value>,
    monoid: M,
}

impl<M: Commutative> FenwickTree<M> {
    /// 列 `values` を順に `a[0], a[1], …` とする木を作る。O(n)。
    ///
    /// `values` は有限の列（配列・`Vec`・イテレータなど）で、空でもよい。`monoid` は演算を表す値。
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

    /// 長さ `n` で、全要素が演算の単位元（`Additive` なら 0、`Max` なら型の最小値）の木を作る。O(n)。
    ///
    /// ```
    /// use competition::{Additive, FenwickTree};
    /// let a = FenwickTree::with_len(3, Additive::<usize>::new());
    /// assert_eq!(a.as_slice(), [0, 0, 0]);
    /// ```
    pub fn with_len(n: usize, monoid: M) -> Self {
        let values: Vec<M::Value> = (0..n).map(|_| monoid.identity()).collect();
        Self::new(values, monoid)
    }

    /// `a[i] ← a[i] · x`。`·` は木に渡した演算（`Additive` なら `+`、`Max` なら `max`）。
    ///
    /// `i >= a.len()` なら、何も変更せずにパニックする。O(log n)。
    pub fn op_at(&mut self, i: usize, x: M::Value) {
        self.values[i] = self.monoid.op(&self.values[i], &x);
        self.apply(i, &x);
    }

    /// 先頭 `r` 個の値を演算した `a[0] · a[1] · … · a[r-1]` を返す。`a[r]` は含まない。
    ///
    /// `·` は木に渡した演算（`Additive` なら `+`、`Max` なら `max`）。
    /// `r == 0` なら単位元（`Additive` なら 0、`Max` なら型の最小値）を返す。
    /// `r > a.len()` ならパニックする。O(log n)。
    ///
    /// ```
    /// use competition::{FenwickTree, Max};
    /// let a = FenwickTree::new([3, 1, 4], Max::new());
    /// assert_eq!(a.prefix_fold(2), 3); // max(3, 1)
    /// ```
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

    /// 列の長さを返す。O(1)。
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// 長さが 0 なら `true` を返す。O(1)。
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// 現在の列 `[a[0], a[1], …]` をスライスとして返す。O(1)。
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
    /// `a[i] ← x`。位置 `i` の値を `x` に置き換える。逆元のある演算（符号付き整数の `Additive` など）で使える。
    ///
    /// `i >= a.len()` なら、何も変更せずにパニックする。O(log n)。差 `x - a[i]` も値の型で表せること。
    pub fn set(&mut self, i: usize, x: M::Value) {
        let delta = self.monoid.op(&self.monoid.inv(&self.values[i]), &x);
        self.apply(i, &delta);
        self.values[i] = x;
    }

    /// `a[i]` と `a[j]` の値を交換する。逆元のある演算（符号付き整数の `Additive` など）で使える。
    ///
    /// `i` か `j` が `a.len()` 以上なら、何も変更せずにパニックする。O(log n)。
    /// 差 `a[j] - a[i]` と、その逆元 `a[i] - a[j]` も値の型で表せること。符号付き整数の和では、差が型の最小値になってもいけない。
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

    /// 区間 `l..r` の値を演算した `a[l] · a[l+1] · … · a[r-1]` を返す。逆元のある演算（符号付き整数の `Additive` など）で使える。
    ///
    /// 空の区間では単位元（`Additive` なら 0）を返す。`..`・`l..`・`..r`・`l..=r` なども渡せる。
    /// `l > r` か `r > a.len()` ならパニックする。`..=usize::MAX` のように、半開区間に直すと添字があふれる範囲でもパニックする。
    /// 先頭 `l` 個の値の逆元も、値の型で表せること。O(log n)。
    ///
    /// ```
    /// use competition::{Additive, FenwickTree};
    /// let a = FenwickTree::new([3_i64, 1, 4, 1], Additive::new());
    /// assert_eq!(a.fold(1..3), 1 + 4);
    /// ```
    pub fn fold(&self, range: impl RangeBounds<usize>) -> M::Value {
        let (start, end) = collection::resolve_range(range, self.len());
        let left = self.monoid.inv(&self.prefix_fold(start));
        self.monoid.op(&left, &self.prefix_fold(end))
    }
}

/// 列 `values` を順に `a[0], a[1], …` とする木を作る。O(n)。[`FenwickTree::new`] と同じ。
pub fn fenwick_tree<M: Commutative>(
    values: impl IntoIterator<Item = M::Value>,
    monoid: M,
) -> FenwickTree<M> {
    FenwickTree::new(values, monoid)
}

/// イテレータから [`FenwickTree`] を作る `values.fenwick_tree(m)` を使えるようにするトレイト。
pub trait FenwickTreeExt: Iterator {
    /// イテレータが返す値を順に `a[0], a[1], …` とする木を作る。O(n)。[`FenwickTree::new`] と同じ。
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

    /// `a[i]` の現在の値への参照を返す。`i >= a.len()` ならパニックする。O(1)。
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
    /// `key` が有効な添字（`key < a.len()`）なら `true` を返す。O(1)。
    fn has_key(&self, key: &usize) -> bool {
        *key < self.len()
    }
}

impl<M: Commutative> LookupExt for FenwickTree<M> {
    /// `key < a.len()` なら `Some(&a[key])`、範囲外なら `None` を返す。O(1)。
    fn lookup(&self, key: &usize) -> Option<&M::Value> {
        self.values.get(*key)
    }
}

impl<M: Commutative> EntriesExt for FenwickTree<M> {
    type KeyRef<'a>
        = usize
    where
        Self: 'a;

    /// 添字と値の組 `(0, &a[0]), (1, &a[1]), …` を添字の昇順に返す。全体で O(n)。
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
    /// `a[key] ← a[key] + delta`。位置 `key` の値に `delta` を加える。
    ///
    /// `key >= a.len()` なら、何も変更せずにパニックする。O(log n)。
    fn add_at(&mut self, key: usize, delta: T) {
        self.op_at(key, delta);
    }
}

impl<T: PartialOrd> ChminAtExt for FenwickTree<Min<T>>
where
    Min<T>: Commutative<Value = T>,
{
    /// `value < a[key]` のときだけ `a[key] ← value` とする。
    ///
    /// 置き換えたら `true`、そうでなければ `false` を返す。
    /// `key >= a.len()` なら、何も変更せずにパニックする。O(log n)。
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
    /// `value > a[key]` のときだけ `a[key] ← value` とする。
    ///
    /// 置き換えたら `true`、そうでなければ `false` を返す。
    /// `key >= a.len()` なら、何も変更せずにパニックする。O(log n)。
    fn chmax_at(&mut self, key: usize, value: T) -> bool {
        let update = value > self.values[key];
        if update {
            self.apply(key, &value);
            self.values[key] = value;
        }
        update
    }
}
