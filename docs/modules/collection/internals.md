# コレクションの操作別トレイト

データ構造を差し替えても、共通する操作を同じ呼び方で書ける。[実装](../../../src/collection.rs)では 1 操作に 1 トレイトを用意し、呼び出し側は使う操作だけを要求する。例えば読み取りと代入には `LookupExt + SetExt` で足りる。

[提出例](#提出コードで何が変わるか) · [公開 API](#公開-api) · [型ごとの対応表](#対応表と計算量) · [検証条件](#検証条件)

## 提出コードで何が変わるか

### 一点代入と区間和

初期値がすべて 0 の列に対し、一点代入と半開区間の和の照会を順に処理する。以下は擬似 `solve`。整数の演算結果は `i64` に収まるとする。

```rust
use competition::SetExt;

let mut a = vec![0_i64; n];
for query in queries {
    match query {
        Assign(i, x) => a.set(i, x),
        Sum(l, r) => println!("{}", a[l..r].iter().sum::<i64>()),
    }
}
```

[セグメント木 `SegmentTree`](../segment-tree/README.md)（#39）を使う場合。構築と照会の行を変える。両方で `0 <= i < n`、`0 <= l <= r <= n` が必要になる。

```rust
use competition::{Additive, SegmentTree};

let mut a = SegmentTree::with_len(n, Additive::<i64>::new());
for query in queries {
    match query {
        Assign(i, x) => a.set(i, x),
        Sum(l, r) => println!("{}", a.fold(l..r)),
    }
}
```

`Vec` では代入が定数時間、照会が区間長に比例する。セグメント木ではどちらも対数時間になる。`a.set(i, a[i] + 1)` も両方で使えるようにする。セグメント木の `a[i]` は読み取りに限り、`set` が戻るまでに集約値を更新する。

### 疎な連想配列

[Library Checker の Associative Array](https://judge.yosupo.jp/problem/associative_array)（`associative_array`）。キーと値は最大 10¹⁸ なので `u64` で扱う。`BTreeMap` でも同じループを使える。

```rust
use competition::{LookupExt, SetExt};
use std::collections::HashMap;

let mut a = HashMap::<u64, u64>::new();
for query in queries {
    match query {
        Assign(k, v) => a.set(k, v),
        Read(k) => println!("{}", a.lookup(&k).copied().unwrap_or(0)),
    }
}
```

未登録キーを 0 と読むのはこの問題の規則。明示的に 0 を代入したキーは登録済みなので、`lookup` は `Some(&0)` を返す。

### 代入・加算・最小値更新を同じ関数で使う

各キーの初期値は 0 とする。代入、加算、現在値と候補の小さい方への更新を順に行う。小さい連番なら `vec![0_i64; n]`、キーが疎なら `BTreeMap::<usize, i64>::new()` を渡す。操作列のキーは `0..n`、加算結果は `i64` の範囲内とする。

```rust
use competition::{AddAtExt, ChminAtExt, LookupExt, SetExt};

fn apply<C>(a: &mut C, queries: &[(usize, i64, i64, i64)])
where
    C: SetExt<Key = usize, Value = i64> + AddAtExt + ChminAtExt + LookupExt + ?Sized,
{
    for &(k, x, delta, cap) in queries {
        a.set(k, x);
        a.add_at(k, delta);
        a.chmin_at(k, cap);
        println!("{}", a.lookup(&k).unwrap());
    }
}
```

各回で先に代入しているため、どちらの型でも更新後は `min(x + delta, cap)` になる。最初の操作が `chmin_at(k, 5)` なら、未登録の Map は 5 を挿入し、0 で初期化した列は 0 を保つ。初期状態をそろえる必要がある。

## 公開 API

`competition::collection` を公開し、クレート直下には `CollectionTypes` と各操作のトレイトだけを名前を指定して再公開する。`use competition::{LookupExt, SetExt};` で `a.lookup(&k)` と `a.set(k, v)` を使える。

以下の 17 操作と[区間集約](../fold/README.md)の `fold` を合わせた 18 個の自由関数を `competition::collection` 配下に置く。`use competition::*;` で `len` や `swap` などの一般名を持ち込まないようにする。例えば `use competition::collection;` と `use std::mem::swap;` を併用し、位置の交換は `collection::swap(&mut a, i, j)`、変数の交換は `swap(&mut x, &mut y)` と書き分ける。

### 型と読み取り

`CollectionTypes` は 1 つのコレクションに対応するキー型と値型を一度だけ定める。操作は持たない。`LookupExt + SetExt` のように複数の境界を組み合わせても、`Key` と `Value` が一意に決まる。読み取り専用の型は更新系を、長さが変わらない型は伸縮操作を実装する必要がない。

```rust
pub trait CollectionTypes {
    type Key;
    type Value;
}

pub trait LenExt {
    fn len(&self) -> usize;
}

pub trait IsEmptyExt {
    fn is_empty(&self) -> bool;
}

pub trait HasKeyExt: CollectionTypes {
    fn has_key(&self, key: &Self::Key) -> bool;
}

pub trait LookupExt: CollectionTypes {
    fn lookup(&self, key: &Self::Key) -> Option<&Self::Value>;
}

pub trait EntriesExt: CollectionTypes {
    type KeyRef<'a>: std::borrow::Borrow<Self::Key> where Self: 'a;
    fn entries(&self) -> impl Iterator<Item = (Self::KeyRef<'_>, &Self::Value)> + '_;
}
```

- `len()` は登録キー数。列では要素数、集合と Map では登録数、`CountTable` では `distinct()` と同じ。`is_empty()` は登録キーが 0 個かどうかを返す。空判定だけが必要な呼び出し側は `IsEmptyExt` だけを要求できる。
- `has_key(&k)` はキーの有無を返し、`lookup(&k).is_some()` と一致する。列では `k < len()` を調べるので、要素の値を探す `slice.contains(&x)` とは用途が異なる。
- `lookup` は登録済みなら値への共有参照、範囲外や未登録なら `None` を返す。戻り値の寿命はコレクションの借用に結び付く。`get` は標準の列と Map で引数が異なるため共通名を分ける。初版のキー引数は `&Key` に統一し、例えば `String` キーを `&str` で引く場合は各型の既存 API を使う。
- `entries()` は登録済みの全組を 1 回ずつ返す。列では `KeyRef<'a> = usize` で添字の昇順、他の型では `&'a K` で木と回数表はキーの昇順、ハッシュ表は順不同。ジェネリックな処理では `Borrow::borrow(&key)` で `&C::Key` を得られる。列の添字は生成し、格納済みのキー・値は複製しない。通常の要素走査には既存の `IntoIterator` も使える。

### 値の更新

```rust
pub trait SetExt: CollectionTypes {
    fn set(&mut self, key: Self::Key, value: Self::Value);
}

pub trait AddAtExt: CollectionTypes {
    fn add_at(&mut self, key: Self::Key, delta: Self::Value);
}

pub trait ChminAtExt: CollectionTypes {
    fn chmin_at(&mut self, key: Self::Key, value: Self::Value) -> bool;
}

pub trait ChmaxAtExt: CollectionTypes {
    fn chmax_at(&mut self, key: Self::Key, value: Self::Value) -> bool;
}

pub trait SwapExt: CollectionTypes<Key = usize> {
    fn swap(&mut self, i: usize, j: usize);
}
```

- `set` は[型ごとの登録規則](#代入と差し替え時の注意点)に従う代入で、`add_at` は現在値への加算。どちらも戻り値は `()`。列・Map の加算は `Value: AddAssign<Value>` を要求し、登録済みなら `+=` に従う。未登録の Map は `delta` をそのまま挿入する（0 も登録）。`CountTable` では `add_many(key, delta)` と同じで、0 件は登録しない。負の増分は符号付きの値型で扱う。
- `chmin_at`・`chmax_at` は列と Map で `Value: PartialOrd` のときに提供する。有効なキーに対して次の表のとおりに動く。登録済みの比較は[値の chmin・chmax](../chmin-chmax/README.md) とそろえる。
- `CountTable` には `ChminAtExt`・`ChmaxAtExt` を実装しない。未登録を 0 件とみなすと、正の候補での最小値更新は Map の初回挿入と一致しない。また、候補が 0 なら登録状態を維持できない。
- `_at` を付けて `CountTable::add(k)`（1 件追加）や値自身の `chmin(x)` と区別する。所属の指定だけで足りる Set にはこの 3 操作を提供しない。
- `swap` は 2 位置の値を交換し、同じ有効位置なら何もしない。列の更新はすべて 0 始まりで、対象添字のいずれかが範囲外なら変更前にパニックする。

| 更新前の状態 | `chmin_at(k, v)` | `chmax_at(k, v)` |
|---|---|---|
| 未登録の有効なキー（Map） | 比較せず `v` を挿入し `true` | 比較せず `v` を挿入し `true` |
| 登録済みで現在値が `old` | `v < old` のときだけ置換し `true` | `v > old` のときだけ置換し `true` |
| 列の範囲外 | 変更前にパニック | 変更前にパニック |

登録済みで置換しない場合は同値・比較不能を含めて `false`。いずれの操作も `true` のときは候補が登録済みになり、`false` のときは値も登録状態も変わらない。

### キーの追加・削除と列の伸縮

```rust
pub trait InsertIfAbsentExt: CollectionTypes {
    fn insert_if_absent(&mut self, key: Self::Key, value: Self::Value) -> bool;
}

pub trait EraseExt: CollectionTypes {
    fn erase(&mut self, key: &Self::Key) -> Option<Self::Value>;
}

pub trait ClearExt {
    fn clear(&mut self);
}

pub trait PushExt: CollectionTypes<Key = usize> {
    fn push(&mut self, value: Self::Value);
}

pub trait PopExt: CollectionTypes<Key = usize> {
    fn pop(&mut self) -> Option<Self::Value>;
}

pub trait InsertAtExt: CollectionTypes<Key = usize> {
    fn insert_at(&mut self, index: usize, value: Self::Value);
}

pub trait RemoveAtExt: CollectionTypes<Key = usize> {
    fn remove_at(&mut self, index: usize) -> Self::Value;
}
```

- `insert_if_absent` は登録済みなら変更せず `false`。未登録なら `set` と同じ結果にし、新規登録したときだけ `true`。Set の `false` と回数表の 0 は新規登録にならない。Map はどちらも値として登録できる。
- `erase` はキーごと削除し、削除前の値を返す。未登録なら `None`。Set では `Some(true)`、回数表では `Some(旧回数)` を返す。`CountTable::remove` は 1 件だけ減らすので区別する。`clear` は全登録を消して空にする。列では長さを 0 にし、回数表では総数も 0 にする。容量の解放は保証しない。
- `push` は末尾に 1 個追加し、`pop` は末尾を取り出す。空なら `pop` は `None`。`insert_at(i, x)` は `i <= len()` で位置 `i` 以降を右にずらし、そこに挿入する。`remove_at(i)` は `i < len()` で値を返し、後続を左に詰める。範囲外は変更前にパニック。列の挿入・削除は他のキーの意味が変わるので、Map の操作と区別する。

### 自由関数

各関数は対応するトレイトの同名メソッドに委譲する。例えば `set` は `SetExt::set(a, k, v)` を呼ぶ。型別に異なるロジックを持つヘルパーは作らない。

```rust
pub fn len<C: LenExt + ?Sized>(a: &C) -> usize;
pub fn is_empty<C: IsEmptyExt + ?Sized>(a: &C) -> bool;
pub fn has_key<C: HasKeyExt + ?Sized>(a: &C, k: &C::Key) -> bool;
pub fn lookup<'a, C: LookupExt + ?Sized>(a: &'a C, k: &C::Key) -> Option<&'a C::Value>;
pub fn entries<'a, C: EntriesExt + ?Sized>(a: &'a C)
    -> impl Iterator<Item = (C::KeyRef<'a>, &'a C::Value)> + 'a;
pub fn set<C: SetExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value);
pub fn add_at<C: AddAtExt + ?Sized>(a: &mut C, k: C::Key, delta: C::Value);
pub fn chmin_at<C: ChminAtExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) -> bool;
pub fn chmax_at<C: ChmaxAtExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) -> bool;
pub fn swap<C: SwapExt + ?Sized>(a: &mut C, i: usize, j: usize);
pub fn insert_if_absent<C: InsertIfAbsentExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) -> bool;
pub fn erase<C: EraseExt + ?Sized>(a: &mut C, k: &C::Key) -> Option<C::Value>;
pub fn clear<C: ClearExt + ?Sized>(a: &mut C);
pub fn push<C: PushExt + ?Sized>(a: &mut C, v: C::Value);
pub fn pop<C: PopExt + ?Sized>(a: &mut C) -> Option<C::Value>;
pub fn insert_at<C: InsertAtExt + ?Sized>(a: &mut C, i: usize, v: C::Value);
pub fn remove_at<C: RemoveAtExt + ?Sized>(a: &mut C, i: usize) -> C::Value;
```

`Vec` と `[T]` の両方に直接実装し、固定長配列はスライスにして使う。`collection::set(&mut a[l..r], i, x)` の添字は切り出した区間の先頭から数える。自由関数の `collection::set(&mut a, i, a[i] + 1)` は引数の借用が競合するため、値を先に計算するか `a.set(i, a[i] + 1)` と書く。

通常のメソッド呼び出しでは固有メソッドが選ばれることがある。`len`・`is_empty`・`clear`・`push`・`pop`・`swap` など同名の操作は既存の実装に委譲し、結果をそろえる。例えば `Vec` のトレイト実装では `Vec::push(self, value)` や `self.as_mut_slice().swap(i, j)` と書き、再帰を避ける。呼び出し側でトレイトを指定する場合は `PushExt::push(&mut a, value)` と書く。

## 対応表と計算量

[静的な累積和 `PrefixSums`](../prefix-sums/internals.md#静的な累積和-prefixsums) は次の表の読み取り 5 操作と、別途定めた [`FoldExt`](../fold/README.md) を実装する。キーは `usize`、値は群の要素で、読み取りはスライスと同じ。更新操作は持たない。

○ は初版で実装、△ は値型が上記の演算を満たすときに実装、— は対象外。Map と Set はそれぞれハッシュ表版と木版を含む。

| 操作 | `Vec` | `[T]` | Map | Set | `CountTable` |
|---|:---:|:---:|:---:|:---:|:---:|
| `len`・`is_empty`・`has_key`・`lookup`・`entries` | ○ | ○ | ○ | ○ | ○ |
| `set` | ○ | ○ | ○ | ○ | ○ |
| `add_at` | △ | △ | △ | — | ○ |
| `chmin_at`・`chmax_at` | △ | △ | △ | — | — |
| `swap` | ○ | ○ | — | — | — |
| `insert_if_absent`・`erase` | — | — | ○ | ○ | ○ |
| `clear` | ○ | — | ○ | ○ | ○ |
| `push`・`pop`・`insert_at`・`remove_at` | ○ | — | — | — | — |

[列](../../../src/collection/sequence.rs)の更新は添字で対象に直接アクセスする。[Map](../../../src/collection/map.rs) の加算と比較更新は `entry` で登録状態を一度調べる。未登録なら候補をそのまま格納し、登録済みなら格納値に対して `+=`・`chmin`・`chmax` のいずれかを 1 回行う。これで未登録と値 0 を区別でき、値の複製や初期値の生成も不要になる。

[集合](../../../src/collection/set.rs)の登録値は常に `&true` を返す。要素ごとに真偽値を格納せず、`lookup` と `entries` が返す真偽値の参照先のアドレスが一致する保証はない。

`CountTable::count` と `iter` は回数を値で返す。参照が必要な `LookupExt` と `EntriesExt` は `count_table` モジュール内で実装し、内部の表から借用する。[回数表の提出形](../count-table/internals.md#提出形の検証)には `chmin_chmax`・`collection`・`count_table` が必要で、共通の展開処理が不足分を補う。回数を変更する全操作で、各回数と総数が `usize` に収まることを前提とする。

以下の型境界はキーを探索・更新する場合を示す。長さの取得や走査などは、呼び出す既存 API に必要な境界だけを付ける。代入には値の比較や複製を要求しない。

| 初版の対象 | 追加の型境界 | Key | Value | 1 回の時間 |
|---|---|---|---|---|
| `Vec<T>`・`[T]` | なし | `usize` | `T` | O(1) |
| `HashMap<K, V, S>` | `K: Eq + Hash`、`S: BuildHasher` | `K` | `V` | 期待償却 O(1) |
| `BTreeMap<K, V>` | `K: Ord` | `K` | `V` | O(log(d + 2)) |
| `HashSet<K, S>` | `K: Eq + Hash`、`S: BuildHasher` | `K` | `bool` | 期待償却 O(1) |
| `BTreeSet<K>` | `K: Ord` | `K` | `bool` | O(log(d + 2)) |
| `CountTable<K>` | `K: Ord` | `K` | `usize` | O(log(d + 2)) |

表の時間はキーを 1 つ指定する操作の計算量（列の挿入・削除は下記）。`d` は登録キー数（列では長さ）、`b` はハッシュ表の容量とする。比較・ハッシュ計算・値の移動と破棄・値型の演算を定数時間と仮定する。ハッシュ表は衝突の偏りや再確保で 1 回の処理が線形時間になることがある。

- `len`・`is_empty`・列の `swap` は O(1)。`entries` の全走査と `clear` はハッシュ表で O(b + 1)、他の対応型で O(d + 1)。走査時に全件を別の配列に集めない。
- `Vec` の `push` は償却 O(1)、`pop` は O(1)、`insert_at`・`remove_at` は最悪 O(d + 1)。
- 共通化のための別表やキャッシュを持たない。各型のメモリは既存の格納領域に従う。

## 代入と差し替え時の注意点

`set(k, v)` は値を指定する。**代入後にキーが登録されているかどうかは型と値で決まる。** `SetExt + LookupExt` だけを境界にしたコードでは、正常終了後でも `lookup(&k)` が必ず `Some` とは仮定できない。他のキーの値と登録状態は変わらず、同じ指定を繰り返しても結果は変わらない。

| 対象と指定値 | `lookup(&k)` | `has_key(&k)` | `entries()` の該当キー |
|---|---|---|---|
| 列の有効な位置・Map（0 や `false` も含む） | `Some(&v)` | `true` | 1 件 |
| Set の `true`・回数表の正の値 | `Some(&v)` | `true` | 1 件 |
| Set の `false`・回数表の 0 | `None` | `false` | 0 件 |

`len()` は未登録から登録になれば 1 増え、登録から未登録になれば 1 減る。登録状態が同じなら変わらない。`entries().count() == len()` はどの型でも成り立つ。

例えば `seen.set(i, false)` の後、`Vec<bool>` では `Some(&false)`、集合では `None` を読む。所属の有無だけが必要なら `seen.lookup(&i).copied().unwrap_or(false)` と書けば同じ結果になる。回数も `counts.lookup(&k).copied().unwrap_or(0)` で列と回数表を差し替えられる。明示的な 0 と未登録を区別する処理には、0 を保持する Map を選ぶ。

- **列**では `a[i] = x` と同じ位置を置き換える。長さは不変。空列を含め `i >= len()` でパニックする。確保済み容量が大きくても末尾に追加しない。
- **Map** では `insert(k, v)` と同じく、未登録なら追加、登録済みなら値だけを置換する。`false` や 0 に特別な意味はない。
- **Set** では `true` なら `insert(k)`、`false` なら `remove(&k)` に相当する。既存要素への `true`、未登録要素への `false` でも集合は変わらない。
- **[CountTable](../count-table/README.md)** では未登録の回数を 0 とする。旧回数を `old`、指定回数を `v` として、更新後の `total()` は `(total_before - old) + v`。新しい総数が `usize` に収まることを前提とする。古い回数を先に引けば、総数が `usize::MAX` のときに同じ回数を再設定できる。0 を指定するとキーを消し、未登録なら何もしない。`distinct()` は正の回数を持つキー数に一致し、`iter()` や `mode()` に 0 件のキーは現れない。更新時間は回数の差に依存しない。

キーの同一性は各型の `Eq` と `Hash`、または `Ord` に従う。同値だが他のフィールドが異なるキーを渡したとき、登録を保つ更新では登録済みのキー本体を残す。削除して再登録した場合は新しいキーを保持する。

## 後続の木への適用

- [セグメント木 `SegmentTree`](../segment-tree/README.md)（#39）は `Key = usize`、`Value = M::Value`。読み取りの 5 操作と `set`・`swap` はスライスと同じ境界条件にする。長さ・空判定・一点参照・添字の有効性判定は O(1)、全走査は O(n)、更新は O(log(n + 2))。モノイド演算は定数時間とする。可換性・逆元は不要。`IndexMut` や可変スライスを経由して集約の更新を飛ばせないようにする。`Additive`・`Min`・`Max` の木は値の更新も実装し、伸縮はしない（[セグメント木の内部](../segment-tree/internals.md#rust-のトレイト)）。
- [Fenwick 木 `FenwickTree`](../fenwick-tree/README.md)（#43）は条件を満たす操作を選ぶ。元の値を保持するので読み取りの 5 操作を実装する。`add_at` は `Additive` の一点加算に対応し、可換群なら現在値との差を加えて `set` を実現する。`Min`・`Max` は `chmin_at`・`chmax_at` で更新する。可換モノイド一般に代入を要求しない。計算して得た一時値への参照は返せないため、要素を保持しない構造には `LookupExt` を要求しない。
- 区間集約は [`FoldExt`](../fold/README.md)（#101）として別に定める。区間の解釈・空区間・パニックの条件は fold.md の契約に従い、各木はそれぞれの仕様で、必要な演算の条件と計算量を決める。上表の型ではセグメント木・Fenwick 木の実装を必要としない。

## 自作の例題

以下は [自作例の検証手順](../../tools/self-made-problems.md) に従う。3 問とも入力は空白区切り、答えは一意で、出力をトークン列で比較する。擬似 `solve` では入力を読み取った後の処理を示す。表の `/` は改行を表す。

### 代入後に加算し、上限を適用する（`collection_updates`）

上の擬似 `solve` の `apply` を使う。長さ `n` の 0 列に対し、各行で位置 `k` に `x` を代入し、`delta` を加え、`cap` を超えたら `cap` にする。毎回、処理後の位置 `k` の値を 1 行に出力する。

入力は 1 行目が `n q`、続く `q` 行が `k x delta cap`。`1 <= n, q <= 200000`、`0 <= k < n`、残りの各値は −10⁹ 以上 10⁹ 以下。`Vec<i64>` と `BTreeMap<usize, i64>` の両方で検証する。

| 名前 | 入力 | 期待出力 | 確認する境界 |
|---|---|---|---|
| cap | `2 3 / 0 3 4 5 / 1 2 -4 0 / 0 -1 3 2` | `5 / -2 / 2` | 上限超過、負の加算、同値、再代入 |
| negative | `1 2 / 0 0 0 -1 / 0 -1000000000 -1000000000 0` | `-1 / -2000000000` | 負の上限と最小和 |

### 出席状態を指定する（`set_membership`）

番号 `0..n` の全員が欠席している。各指示 `i b` で人 `i` を出席（1）または欠席（0）にし、指示のたびに出席人数を 1 行に出力する。

入力は 1 行目が `n q`、続く `q` 行が `i b`。`1 <= n, q <= 200000`、`0 <= i < n`、`b` は 0 または 1。

```rust
use competition::SetExt;
use std::collections::HashSet;

let mut seen = HashSet::<usize>::new();
for (i, b) in queries {
    seen.set(i, b == 1);
    println!("{}", seen.len());
}
```

標準の集合操作で書くと、更新の 1 行は `if b == 1 { seen.insert(i); } else { seen.remove(&i); }` になる。`BTreeSet` でも `set` と `len` をそのまま使える。`vec![false; n]` に替えると代入は同じだが、`len()` は全員の人数なので出席人数を別途管理する。

| 名前 | 入力 | 期待出力 | 確認する境界 |
|---|---|---|---|
| repeat | `1 5 / 0 0 / 0 1 / 0 1 / 0 0 / 0 0` | `0 / 1 / 1 / 0 / 0` | 未登録の削除、重複登録、再削除 |
| ends | `4 4 / 3 1 / 0 1 / 3 0 / 3 1` | `1 / 2 / 1 / 2` | 両端、他の要素の保持、再登録 |

### 在庫数を上書きする（`set_counts`）

初めはすべての商品が 0 個。商品番号 `k` の在庫を `v` 個にし、更新のたびに総個数と在庫のある商品数をこの順に空白区切りで 1 行に出力する。

入力は 1 行目が `q`、続く `q` 行が `k v`。`1 <= q <= 200000`、`0 <= k <= 10^9`、`0 <= v <= 10000`。総個数は最大 20 億で、32 ビット以上の `usize` に収まる。

```rust
use competition::{CountTable, SetExt};

let mut counts = CountTable::<usize>::new();
for (k, v) in queries {
    counts.set(k, v);
    println!("{} {}", counts.total(), counts.distinct());
}
```

小さな連番のキーなら `vec![0_usize; n]` に対しても `counts.set(k, v)` と書ける。総数と種類数を定数時間で出力するには、代入前の回数を読み、増減と 0 をまたぐ変化を別途数える必要がある。

| 名前 | 入力 | 期待出力 | 確認する境界 |
|---|---|---|---|
| zero | `3 / 0 0 / 0 8 / 0 0` | `0 0 / 8 1 / 0 0` | 未登録への 0、最後のキーの削除 |
| overwrite | `6 / 2 3 / 1000000000 4 / 2 1 / 2 1 / 2 5 / 1000000000 0` | `3 1 / 7 2 / 5 2 / 5 2 / 9 2 / 5 1` | 疎なキー、減少、同値、増加、削除 |

## 検証条件

[契約テスト](../../../tests/collection.rs)は `cargo test --test collection`、非対応の組み合わせは `cargo test --doc` で確認できる。提出形は[公式ケース](../../../tests/library_checker.rs)と[自作例](../../../tests/problems/collection.rs)で検証する。

### 操作ごとの契約テスト

- 対応表の全組で、該当トレイトだけを境界にした関数、`Trait::method` による明示呼び出し、`collection::` 配下の自由関数、同等の固有操作を比較する。特に同名の固有メソッドがある全組で、メソッド記法だけの検査にしない。読み取り専用の型、`?Sized` の部分スライスも渡す。
- 通常のクレート利用と単一ファイルへの展開の両方で `std::mem::swap` と `collection::swap` を併用する。[展開処理](../../../tests/support/expand.rs)は `collection` の子モジュールを展開し、[クレート直下](../../../src/lib.rs)と同じ一覧でトレイトだけを再公開する。標準関数の明示 import がなくても `use competition::*;` だけでは自由関数が入らないことも確認する。
- 代入前の登録状態を変え、[代入の事後条件表](#代入と差し替え時の注意点)の各行について同じ代入を 2 回行う。各回で `lookup`・`has_key`・`len`・`entries` と、未登録を補った所属・回数を別々に照合する。
- 列と Map では登録状態を `Vec<Option<i64>>` で表す小さな愚直解を用意する。固定シードで代入、加算、最小・最大更新、未登録時のみ挿入、削除、全消去を混ぜ、各回の戻り値、長さ、空判定、全キーの有無・値と全走査の結果を比較する。ハッシュ表は結果を整列して比較し、他は順序も検証する。列は全添字を登録済みとして対応操作だけを生成する。
- 空の両 Map への 0 加算と、未登録キーへの最小・最大更新（初回は 0 でも挿入して `true`、同値の再指定は `false`）を確認する。列と Map で登録済みの最小・最大更新、同値、比較不能な浮動小数点値を試す。集合の `false` と回数表の 0 を確認する。登録済みキーへの `insert_if_absent` は値を保持する。回数 3 のキーを `erase` した結果は `Some(3)`、再削除は `None`。空と非空からの `clear` 後に再登録する。
- 列の同一位置・両端の交換、空の `pop`、先頭・末尾の挿入と削除、末尾追加後の取り出し、範囲外の全更新について直接の `Vec` 操作と比較する。読み取りで参照するキーの寿命が値の借用より短くてもよいことを確認する。
- 加算や比較を計数できる型を使い、登録済みの列・Map で 1 回の `add_at` に 1 回の `+=`、最小・最大更新にそれぞれ 1 回の値比較が行われることを確認する。失敗した乱択はシードと操作列を記録する。

### 非対応の操作を検証する方法

各トレイトの doc コメントに Rust 標準の `compile_fail` 例を置き、`cargo test --doc` で実行する。対応表の「—」は操作ごとに、その型が境界を満たさない例を独立させる。例えば次の例は `CountTable<usize>` が `ChminAtExt` を実装しないことを検査する。

```compile_fail
use competition::{ChminAtExt, CountTable};
fn require_min<C: ChminAtExt + ?Sized>() {}
require_min::<CountTable<usize>>();
```

同じ import と関数で `CountTable::<usize>::new()` と `require_min::<Vec<usize>>()` がコンパイルできる通常の例を対にする。これで import や型名の誤りによる見かけ上の成功を検出する。`ChmaxAtExt` も別の例で検査する。条件付き実装は必要な演算を持たない値型でも検査する。

### 代入と回数表

1. **共通契約**。同じ `SetExt` 境界の関数に異なる型を渡す。メソッドと自由関数で同じ操作列を試し、各更新後に全キーの値を愚直解と比較する。長さの違いや列挙順に依存しない。比較用の列は直接添字で更新し、`set` を使わない。
   - 小さな `usize` キーと符号付き値で `Vec`・部分スライス・両 Map を比較する。未登録は比較時だけ 0 と読み、登録の有無は別に確認する。[`SegmentTree`](../segment-tree/README.md) は型ごとに使える更新が異なるので、[専用のテスト](../../../tests/segment_tree.rs)で `Vec` との一致と区間集約を確認する。
   - 真偽値で両 Set と `Vec<bool>`、回数で `CountTable` と `Vec<usize>` を比較する。所属数、総数、正のキー数は列を毎回走査して求める。乱択はシードを固定し、失敗時にシードと操作列を残す。
2. **固定ケース**。空列、長さ 1、先頭・末尾、`i == len()` と `usize::MAX` のパニック、部分スライスの外側が不変なことを確認する。両 Map の新規・上書き・0 の保持、両 Set の重複・削除・再登録、同値なキー本体の保持も調べる。非 `Clone` のキーと値、独自の `BuildHasher`、比較を実装しない値も使う。
3. **回数表**。`add`・`add_many`・`remove` と混ぜて、`count`・`total`・`distinct`・`iter`・`mode`・空判定・等値性を照合する。単一キーに `usize::MAX → usize::MAX → 1 → 0` を代入し、中間オーバーフローや差分に比例する反復を検出する。

### 提出形と時間制限

両 Map で [Library Checker の検証手順](../../tools/library-checker.md) に従い、`associative_array` の公式サンプルと上限ケースを公式チェッカーで確認する。自作 3 問は全サンプルと小さな乱択を独立な愚直解で検証する。在庫の愚直解は入力に登場するキーだけを列に並べて線形探索する。

自作の上限ケースは各問 20 万操作。全キーが異なる場合と、同じキーを繰り返す場合を用意する。`collection_updates` は `n = 200000` で上限超過と未満を交互に作る。`set_membership` は `n = 200000` で出席と欠席、`set_counts` は 0 と 10000 を交互に指定し、各ケースの全出力を確かめる。

| 対象と入力 | テスト側の実行条件 | 提出形のビルド | 1 ケースの上限 |
|---|---|---|---|
| `associative_array`（両 Map、最大 100 万操作） | `cargo test --release --test library_checker` で対象の ignored テストを指定 | `rustc --edition=2024 -O` | 5 秒 |
| 自作 3 問の上限ケース | `cargo test --release --test problems` | `rustc --edition=2024 -O` | 5 秒 |
| 自作 3 問の上限ケース | `cargo test --test problems` | `rustc --edition=2024 -O` | 15 秒 |

- [公式ケースのテスト](../../../tests/library_checker.rs)は `verify_with_time_limit` に 5 秒を渡す。[自作例のテスト](../../../tests/problems.rs)はテスト側の `cfg!(debug_assertions)` が有効なら 15 秒、無効なら 5 秒を `Submission::run` に渡す。通常のテストで並行実行時の負荷による誤失敗を減らすため、15 秒は停止検知用の余裕を持たせた上限とする。性能判定は release 側の 5 秒で行う。
- [計測範囲](../../../tests/support/run.rs)は各提出プログラムの起動直後から終了を確認するまでの経過時間。入出力を含み、入力生成・コンパイル・出力照合は含めない。実測値は次節に記す。

### 提出形の計測結果

Debian GNU/Linux 13（x86_64）、AMD EPYC 9V74（3 論理 CPU、割り当て上限 2 コア相当）、メモリ上限 8 GiB、rustc 1.100.1 で計測した。すべての提出形を `rustc --edition=2024 -O` でコンパイルし、ケースを直列に 1 回ずつ実行した。時間は約 5 ms ごとに終了を確認したときの経過時間で、表示は ms 単位に丸めた。

[公式データの生成手順](../../tools/library-checker.md#associative-array-を検証する)の後、次のコマンドを実行した。

```bash
python3 .library-checker/problems/generate.py -p static_range_count_distinct
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact associative_array static_range_count_distinct_count_table --test-threads=1 --nocapture
cargo test --release --test problems collection:: -- --test-threads=1 --nocapture
cargo test --test problems collection:: -- --test-threads=1 --nocapture
```

[Associative Array](../../../examples/library_checker_associative_array.rs) は最大 100 万操作、各ケースの上限は 5 秒。公式チェッカーで両 Map とも全 20 ケースが成功した。最長はどちらも `max_many_updates_00` だった。

| 実装 | 公式サンプル | 全ケースの最長 |
|---|---:|---:|
| HashMap | 5 ms | 358 ms |
| BTreeMap | 5 ms | 346 ms |

自作例は各実装でサンプル 2 件、固定シードの乱択 25 件、上限 2 件の全出力が一致した。表は上限ケース（各 20 万操作）の実測値。各欄は全キーが異なる場合、同一キーを繰り返した場合の順に示す。release は 5 秒以内、debug は 15 秒以内にすべて終了した。

| 提出例 | 実装 | release | debug |
|---|---|---:|---:|
| [collection_updates](../../../examples/collection_updates.rs) | Vec | 20 / 20 ms | 26 / 20 ms |
| [collection_updates](../../../examples/collection_updates.rs) | BTreeMap | 66 / 25 ms | 66 / 25 ms |
| [set_membership](../../../examples/set_membership.rs) | HashSet | 16 / 11 ms | 15 / 10 ms |
| [set_counts](../../../examples/set_counts.rs) | CountTable | 25 / 20 ms | 31 / 20 ms |
