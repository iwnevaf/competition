use std::ops::RangeBounds;

mod map;
mod sequence;
mod set;

/// 各操作が共有するキーと登録値の型。
pub trait CollectionTypes {
    /// 列では 0 始まりの添字。
    type Key;
    /// 集合では bool、回数表では usize。
    type Value;
}

/// 登録キー数を返す。
#[allow(clippy::len_without_is_empty)]
pub trait LenExt {
    /// 登録キー数を返す。
    /// 列では長さ、回数表では正の回数を持つキー数。
    /// O(1)。
    fn len(&self) -> usize;
}

/// [`LenExt::len`] と同じ。
pub fn len<C: LenExt + ?Sized>(a: &C) -> usize {
    LenExt::len(a)
}

/// 登録キーがなければ `true` を返す。
pub trait IsEmptyExt {
    /// 登録キーがなければ `true` を返す。
    /// O(1)。
    fn is_empty(&self) -> bool;
}

/// [`IsEmptyExt::is_empty`] と同じ。
pub fn is_empty<C: IsEmptyExt + ?Sized>(a: &C) -> bool {
    IsEmptyExt::is_empty(a)
}

/// キーが登録済みかを返す。
pub trait HasKeyExt: CollectionTypes {
    /// `key` が登録済み（列では添字が範囲内）なら `true` を返す。
    /// `Vec`・スライス・`PrefixSums`・`SegmentTree`・`FenwickTree` は O(1)、
    /// ハッシュ表は期待償却 O(1)、`BTreeMap`・`BTreeSet`・`CountTable` は O(log n)。
    fn has_key(&self, key: &Self::Key) -> bool;
}

/// [`HasKeyExt::has_key`] と同じ。
pub fn has_key<C: HasKeyExt + ?Sized>(a: &C, k: &C::Key) -> bool {
    HasKeyExt::has_key(a, k)
}

/// 登録値を借用する。
pub trait LookupExt: CollectionTypes {
    /// `key` の現在の値を `Some(&a[key])` で返す。未登録・範囲外なら `None`。
    /// 集合の登録値は `true`。
    /// `Vec`・スライス・`PrefixSums`・`SegmentTree`・`FenwickTree` は O(1)、
    /// ハッシュ表は期待償却 O(1)、`BTreeMap`・`BTreeSet`・`CountTable` は O(log n)。
    fn lookup(&self, key: &Self::Key) -> Option<&Self::Value>;
}

/// [`LookupExt::lookup`] と同じ。
pub fn lookup<'a, C: LookupExt + ?Sized>(a: &'a C, k: &C::Key) -> Option<&'a C::Value> {
    LookupExt::lookup(a, k)
}

/// 全登録を一度ずつ列挙する。
pub trait EntriesExt: CollectionTypes {
    /// 列は添字を生成し、他の型は格納済みのキーを借用する。
    type KeyRef<'a>: std::borrow::Borrow<Self::Key>
    where
        Self: 'a;
    /// 全登録を一度ずつ列挙する。
    /// ハッシュ表は順不同、他はキーの昇順。
    /// 全走査は容量（ハッシュ表以外は登録数）に比例する。
    fn entries(&self) -> impl Iterator<Item = (Self::KeyRef<'_>, &Self::Value)> + '_;
}

/// [`EntriesExt::entries`] と同じ。
pub fn entries<'a, C: EntriesExt + ?Sized>(
    a: &'a C,
) -> impl Iterator<Item = (C::KeyRef<'a>, &'a C::Value)> + 'a {
    EntriesExt::entries(a)
}

/// 区間の指定を、長さ `len` の列の半開区間 `(start, end)` に直す。不正な区間はパニックする。
pub(crate) fn resolve_range(range: impl RangeBounds<usize>, len: usize) -> (usize, usize) {
    let start = match range.start_bound() {
        std::ops::Bound::Included(&i) => i,
        std::ops::Bound::Excluded(&i) => i.checked_add(1).expect("区間の始点が大きすぎます"),
        std::ops::Bound::Unbounded => 0,
    };
    let end = match range.end_bound() {
        std::ops::Bound::Included(&i) => i.checked_add(1).expect("区間の終点が大きすぎます"),
        std::ops::Bound::Excluded(&i) => i,
        std::ops::Bound::Unbounded => len,
    };
    assert!(start <= end && end <= len, "不正な区間です");
    (start, end)
}

/// 列の任意の区間を左から順に集約する。
pub trait FoldExt: CollectionTypes<Key = usize> {
    /// スライスと同じ境界で指定した区間を集約する。空区間では単位元を返す。
    /// 始点が終点を超える場合、範囲外の場合、境界の変換であふれる場合はパニックする。
    /// 計算量は実装に依存する。
    fn fold(&self, range: impl RangeBounds<usize>) -> Self::Value;
}

/// [`FoldExt::fold`] と同じ。
///
/// ```
/// use competition::*;
/// let a = PrefixSums::from_unsigned([2_u64, 3, 5]);
/// assert_eq!(collection::fold(&a, 1..), 8);
/// ```
///
/// ```compile_fail,E0425
/// use competition::*;
/// let a = PrefixSums::from_unsigned([2_u64, 3, 5]);
/// fold(&a, 1..);
/// ```
pub fn fold<C: FoldExt + ?Sized>(a: &C, range: impl RangeBounds<usize>) -> C::Value {
    FoldExt::fold(a, range)
}

/// 型ごとの登録規則に従って代入する。
pub trait SetExt: CollectionTypes {
    /// `a[key] ← value`。`key` の値を `value` に置き換える。
    /// Map は 0 や `false` も登録し、集合の `false` と回数表の 0 は登録を消す。
    /// 回数表は総数が `usize` に収まること。
    /// 列の範囲外は変更前にパニックする。
    /// `Vec`・スライスは O(1)、ハッシュ表は期待償却 O(1)、
    /// `SegmentTree`・`FenwickTree`・`BTreeMap`・`BTreeSet`・`CountTable` は O(log n)。
    fn set(&mut self, key: Self::Key, value: Self::Value);
}

/// [`SetExt::set`] と同じ。
pub fn set<C: SetExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) {
    SetExt::set(a, k, v)
}

/// 登録値に `+=` で加算する。
///
/// ```
/// use competition::AddAtExt;
/// # struct Value;
/// # let _ = std::collections::HashSet::<usize>::new();
/// # let _ = std::collections::BTreeSet::<usize>::new();
/// # let _ = Vec::<Value>::new();
/// # let _ = std::collections::HashMap::<usize, Value>::new();
/// # let _ = std::collections::BTreeMap::<usize, Value>::new();
/// # let _: &[Value] = &[];
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// struct Value;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<Vec<Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// struct Value;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<[Value]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// struct Value;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// struct Value;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, Value>>();
/// ```
pub trait AddAtExt: CollectionTypes {
    /// `a[key] ← a[key] + delta`。`key` の値に `delta` を加える。
    /// 未登録の Map は増分をそのまま登録する。
    /// 回数表は 0 件を無視し、総数が `usize` に収まること。
    /// 列の範囲外は変更前にパニックする。
    /// `Vec`・スライスは O(1)、ハッシュ表は期待償却 O(1)、
    /// `SegmentTree`・`FenwickTree`・`BTreeMap`・`CountTable` は O(log n)。
    fn add_at(&mut self, key: Self::Key, delta: Self::Value);
}

/// [`AddAtExt::add_at`] と同じ。
pub fn add_at<C: AddAtExt + ?Sized>(a: &mut C, k: C::Key, delta: C::Value) {
    AddAtExt::add_at(a, k, delta)
}

/// キーを指定して最小値を更新する。
///
/// ```
/// use competition::ChminAtExt;
/// # struct Value;
/// # let _ = std::collections::HashSet::<usize>::new();
/// # let _ = std::collections::BTreeSet::<usize>::new();
/// # let _ = competition::CountTable::<usize>::new();
/// # let _ = Vec::<Value>::new();
/// # let _ = std::collections::HashMap::<usize, Value>::new();
/// # let _ = std::collections::BTreeMap::<usize, Value>::new();
/// # let _: &[Value] = &[];
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// struct Value;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<Vec<Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// struct Value;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<[Value]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// struct Value;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// struct Value;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, Value>>();
/// ```
pub trait ChminAtExt: CollectionTypes {
    /// `value < a[key]` のときだけ `a[key] ← value` とし、置き換えたら `true` を返す。
    /// 未登録の Map には `value` を挿入して `true` を返す。
    /// 列の範囲外は変更前にパニックする。
    /// `Vec`・スライスは O(1)、ハッシュ表は期待償却 O(1)、
    /// `SegmentTree`・`FenwickTree`・`BTreeMap` は O(log n)。
    fn chmin_at(&mut self, key: Self::Key, value: Self::Value) -> bool;
}

/// [`ChminAtExt::chmin_at`] と同じ。
pub fn chmin_at<C: ChminAtExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) -> bool {
    ChminAtExt::chmin_at(a, k, v)
}

/// キーを指定して最大値を更新する。
///
/// ```
/// use competition::ChmaxAtExt;
/// # struct Value;
/// # let _ = std::collections::HashSet::<usize>::new();
/// # let _ = std::collections::BTreeSet::<usize>::new();
/// # let _ = competition::CountTable::<usize>::new();
/// # let _ = Vec::<Value>::new();
/// # let _ = std::collections::HashMap::<usize, Value>::new();
/// # let _ = std::collections::BTreeMap::<usize, Value>::new();
/// # let _: &[Value] = &[];
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// struct Value;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<Vec<Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// struct Value;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<[Value]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// struct Value;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// struct Value;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, Value>>();
/// ```
pub trait ChmaxAtExt: CollectionTypes {
    /// `value > a[key]` のときだけ `a[key] ← value` とし、置き換えたら `true` を返す。
    /// 未登録の Map には `value` を挿入して `true` を返す。
    /// 列の範囲外は変更前にパニックする。
    /// `Vec`・スライスは O(1)、ハッシュ表は期待償却 O(1)、
    /// `SegmentTree`・`FenwickTree`・`BTreeMap` は O(log n)。
    fn chmax_at(&mut self, key: Self::Key, value: Self::Value) -> bool;
}

/// [`ChmaxAtExt::chmax_at`] と同じ。
pub fn chmax_at<C: ChmaxAtExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) -> bool {
    ChmaxAtExt::chmax_at(a, k, v)
}

/// 列の 2 位置を交換する。
///
/// ```
/// use competition::SwapExt;
/// # let _ = std::collections::HashMap::<usize, usize>::new();
/// # let _ = std::collections::BTreeMap::<usize, usize>::new();
/// # let _ = std::collections::HashSet::<usize>::new();
/// # let _ = std::collections::BTreeSet::<usize>::new();
/// # let _ = competition::CountTable::<usize>::new();
/// fn require<C: SwapExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::SwapExt;
/// fn require<C: SwapExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::SwapExt;
/// fn require<C: SwapExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::SwapExt;
/// fn require<C: SwapExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::SwapExt;
/// fn require<C: SwapExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::SwapExt;
/// fn require<C: SwapExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
pub trait SwapExt: CollectionTypes<Key = usize> {
    /// `a[i]` と `a[j]` の値を交換する。
    /// 同じ位置なら何もせず、どちらかが範囲外なら変更前にパニックする。
    /// `Vec`・スライスは O(1)、`SegmentTree`・`FenwickTree` は O(log n)。
    fn swap(&mut self, i: usize, j: usize);
}

/// [`SwapExt::swap`] と同じ。
pub fn swap<C: SwapExt + ?Sized>(a: &mut C, i: usize, j: usize) {
    SwapExt::swap(a, i, j)
}

/// 未登録のときだけ `set` と同じ代入を行い、新規登録なら `true` を返す。
///
/// ```
/// use competition::InsertIfAbsentExt;
/// # let _ = Vec::<usize>::new();
/// fn require<C: InsertIfAbsentExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertIfAbsentExt;
/// fn require<C: InsertIfAbsentExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertIfAbsentExt;
/// fn require<C: InsertIfAbsentExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
pub trait InsertIfAbsentExt: CollectionTypes {
    /// 未登録のときだけ `set` と同じ代入を行い、新規登録なら `true` を返す。
    /// 集合の `false` と回数表の 0 は登録しない。
    /// 回数表の総数は `usize` に収まること。
    /// ハッシュ表は期待償却 O(1)、木・回数表は登録数に対して対数時間。
    fn insert_if_absent(&mut self, key: Self::Key, value: Self::Value) -> bool;
}

/// [`InsertIfAbsentExt::insert_if_absent`] と同じ。
pub fn insert_if_absent<C: InsertIfAbsentExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) -> bool {
    InsertIfAbsentExt::insert_if_absent(a, k, v)
}

/// キーの登録を消して元の値を返す。
///
/// ```
/// use competition::EraseExt;
/// # let _ = Vec::<usize>::new();
/// fn require<C: EraseExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::EraseExt;
/// fn require<C: EraseExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::EraseExt;
/// fn require<C: EraseExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
pub trait EraseExt: CollectionTypes {
    /// キーの登録を消して元の値を返す。
    /// 集合では `Some(true)`、回数表では全回数、未登録では `None`。
    /// ハッシュ表は期待償却 O(1)、木・回数表は登録数に対して対数時間。
    fn erase(&mut self, key: &Self::Key) -> Option<Self::Value>;
}

/// [`EraseExt::erase`] と同じ。
pub fn erase<C: EraseExt + ?Sized>(a: &mut C, k: &C::Key) -> Option<C::Value> {
    EraseExt::erase(a, k)
}

/// 全登録を消す。
///
/// ```
/// use competition::ClearExt;
/// fn require<C: ClearExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ClearExt;
/// fn require<C: ClearExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
pub trait ClearExt {
    /// 全登録を消す。
    /// 列の長さや回数表の総数も 0 にする。
    /// ハッシュ表では容量、他では登録数に比例する時間を要する。
    fn clear(&mut self);
}

/// [`ClearExt::clear`] と同じ。
pub fn clear<C: ClearExt + ?Sized>(a: &mut C) {
    ClearExt::clear(a)
}

/// 末尾に値を追加する。
///
/// ```
/// use competition::PushExt;
/// # let _ = std::collections::HashMap::<usize, usize>::new();
/// # let _ = std::collections::BTreeMap::<usize, usize>::new();
/// # let _ = std::collections::HashSet::<usize>::new();
/// # let _ = std::collections::BTreeSet::<usize>::new();
/// # let _ = competition::CountTable::<usize>::new();
/// fn require<C: PushExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
pub trait PushExt: CollectionTypes<Key = usize> {
    /// 末尾に値を追加する。
    /// 償却 O(1)。
    fn push(&mut self, value: Self::Value);
}

/// [`PushExt::push`] と同じ。
pub fn push<C: PushExt + ?Sized>(a: &mut C, v: C::Value) {
    PushExt::push(a, v)
}

/// 末尾を取り出す。
///
/// ```
/// use competition::PopExt;
/// # let _ = std::collections::HashMap::<usize, usize>::new();
/// # let _ = std::collections::BTreeMap::<usize, usize>::new();
/// # let _ = std::collections::HashSet::<usize>::new();
/// # let _ = std::collections::BTreeSet::<usize>::new();
/// # let _ = competition::CountTable::<usize>::new();
/// fn require<C: PopExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
pub trait PopExt: CollectionTypes<Key = usize> {
    /// 末尾を取り出す。
    /// 空なら `None`。
    /// O(1)。
    fn pop(&mut self) -> Option<Self::Value>;
}

/// [`PopExt::pop`] と同じ。
pub fn pop<C: PopExt + ?Sized>(a: &mut C) -> Option<C::Value> {
    PopExt::pop(a)
}

/// 指定位置以降を右にずらして挿入する。
///
/// ```
/// use competition::InsertAtExt;
/// # let _ = std::collections::HashMap::<usize, usize>::new();
/// # let _ = std::collections::BTreeMap::<usize, usize>::new();
/// # let _ = std::collections::HashSet::<usize>::new();
/// # let _ = std::collections::BTreeSet::<usize>::new();
/// # let _ = competition::CountTable::<usize>::new();
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
pub trait InsertAtExt: CollectionTypes<Key = usize> {
    /// 指定位置以降を右にずらして挿入する。
    /// 末尾への追加も可能。
    /// 長さを超える添字なら変更前にパニックする。
    /// 最悪 O(n)。
    fn insert_at(&mut self, index: usize, value: Self::Value);
}

/// [`InsertAtExt::insert_at`] と同じ。
pub fn insert_at<C: InsertAtExt + ?Sized>(a: &mut C, i: usize, v: C::Value) {
    InsertAtExt::insert_at(a, i, v)
}

/// 指定位置の値を取り出して後続を左に詰める。
///
/// ```
/// use competition::RemoveAtExt;
/// # let _ = std::collections::HashMap::<usize, usize>::new();
/// # let _ = std::collections::BTreeMap::<usize, usize>::new();
/// # let _ = std::collections::HashSet::<usize>::new();
/// # let _ = std::collections::BTreeSet::<usize>::new();
/// # let _ = competition::CountTable::<usize>::new();
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
pub trait RemoveAtExt: CollectionTypes<Key = usize> {
    /// 指定位置の値を取り出して後続を左に詰める。
    /// 範囲外なら変更前にパニックする。
    /// 最悪 O(n)。
    fn remove_at(&mut self, index: usize) -> Self::Value;
}

/// [`RemoveAtExt::remove_at`] と同じ。
pub fn remove_at<C: RemoveAtExt + ?Sized>(a: &mut C, i: usize) -> C::Value {
    RemoveAtExt::remove_at(a, i)
}
