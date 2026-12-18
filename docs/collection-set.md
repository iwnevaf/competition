# コレクション共通の代入（set）

**未実装の仕様（#98）。** `set(key, value)` は、指定したキーの値を `value` にする。提出コードでデータ構造を差し替えるとき、代入する行をそのまま使えるようにする。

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

[セグメント木（#39）](https://github.com/iwnevaf/competition/issues/39) の利用案。構築と照会の行を変える。両方で `0 <= i < n`、`0 <= l <= r <= n` が必要になる。

```rust
use competition::{Additive, SegTree};

let mut a = SegTree::new(n, Additive::<i64>::new());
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
use competition::SetExt;
use std::collections::HashMap;

let mut a = HashMap::<u64, u64>::new();
for query in queries {
    match query {
        Assign(k, v) => a.set(k, v),
        Read(k) => println!("{}", a.get(&k).copied().unwrap_or(0)),
    }
}
```

未登録キーを 0 と読むのはこの問題の規則。明示的に 0 を代入したキーは登録済みなので、`get` は `Some(&0)` を返す。

## 公開 API

`collection_set` モジュールからクレート直下に `SetExt` と `set` を再公開する。メソッド形式には `use competition::SetExt;`、自由関数形式には `use competition::set;` を使う。

```rust
pub trait SetExt {
    type Key;
    type Value;

    fn set(&mut self, key: Self::Key, value: Self::Value);
}

pub fn set<C: SetExt + ?Sized>(target: &mut C, key: C::Key, value: C::Value);
```

- 1 つのコレクション型に対して代入に使うキー型と値型が一意に決まるため、関連型で表す。どちらも値渡しで、戻り値は `()`。旧値や挿入の成否が必要なら各型の固有 API を使う。
- 自由関数は `SetExt::set(target, key, value)` に委譲する。`?Sized` により `set(&mut a[l..r], i, x)` も書ける。このときの `i` は切り出した区間の先頭から数える。
- 更新先も読む場合は `a.set(i, a[i] + 1)` が便利。自由関数の `set(&mut a, i, a[i] + 1)` は引数の借用が競合するため、値を先に計算してから渡す。
- `Vec` とスライスの両方に直接実装する。`fn write<C: SetExt<Key = usize, Value = i64> + ?Sized>(a: &mut C)` のような引数に `&mut vec` と `&mut vec[..]` の両方を渡せる。初版では固定長配列はスライスにして使う。
- ほかのトレイトにも同名のメソッドがある場合は `SetExt::set(&mut a, i, x)` と明示できる。例えば後続の `SegTree` に固有の `set` を用意する場合、トレイト実装からその固有メソッドに委譲し、更新処理を一か所にする。

## 対象型と契約

正常終了後、指定したキーの論理値は渡した値に等しく、他のキーの論理値は変わらない。同じ代入を何度行っても結果は同じになる。これは値の比較を実装に要求するものではない。値型に一律の `Eq`・`Clone`・`Copy`・`Default` 境界を付けない。

| 初版の対象 | 追加の型境界 | Key | Value | 1 回の時間 |
|---|---|---|---|---|
| `Vec<T>`・`[T]` | なし | `usize` | `T` | O(1) |
| `HashMap<K, V, S>` | `K: Eq + Hash`、`S: BuildHasher` | `K` | `V` | 期待償却 O(1) |
| `BTreeMap<K, V>` | `K: Ord` | `K` | `V` | O(log(d + 2)) |
| `HashSet<K, S>` | `K: Eq + Hash`、`S: BuildHasher` | `K` | `bool` | 期待償却 O(1) |
| `BTreeSet<K>` | `K: Ord` | `K` | `bool` | O(log(d + 2)) |
| `CountTable<K>` | `K: Ord` | `K` | `usize` | O(log(d + 2)) |

`d` は更新前の登録キー数。比較・ハッシュ計算・値の移動と破棄を定数時間とする。ハッシュ表は衝突の偏りや再確保で 1 回の処理が登録数に比例することがある。各型が元から持つ記憶領域以外に、共通化のための表やキャッシュは作らない。

- **列**では `a[i] = x` と同じ位置を置き換える。長さは不変。空列を含め `i >= len()` でパニックする。確保済み容量が大きくても末尾に追加しない。
- **Map** では `insert(k, v)` と同じく、未登録なら追加、登録済みなら値だけを置換する。`false` や 0 に特別な意味はない。
- **Set** では `true` なら `insert(k)`、`false` なら `remove(&k)` に相当する。既存要素への `true`、未登録要素への `false` でも集合は変わらない。
- **[CountTable](count-table.md)** では未登録の回数を 0 とする。旧回数を `old`、指定回数を `v` として、更新後の `total()` は `(total_before - old) + v`。新しい総数が `usize` に収まることを前提とする。古い回数を先に引けば、総数が `usize::MAX` のときに同じ回数を再設定できる。0 を指定するとキーを消し、未登録なら何もしない。`distinct()` は正の回数を持つキー数に一致し、`iter()` や `mode()` に 0 件のキーは現れない。更新時間は回数の差に依存しない。

キーの同一性は各型の `Eq` と `Hash`、または `Ord` に従う。同値だが他のフィールドが異なるキーを渡したとき、登録を保つ更新では登録済みのキー本体を残す。削除して再登録した場合は新しいキーを保持する。

## 初版の範囲と後続の木

- 共通操作は `set` のみ。`a.set(i, x)` は `a[i] = x` や `map.insert(i, x)` と同じ 1 行で書ける。主な利点は、集合の挿入・削除の分岐や回数表の差分更新を呼び出し側に持ち込まずに済むこと。型別の短縮ヘルパーは設けない。
- `get` はスライスの添字、Map の借用キー、集合の所属判定で引数や戻り値が異なる。読み取りは各型の API を使う。`CountTable::add(k)` は 1 件増やす操作で、`add(k, delta)` とは引数が異なる。[既存の chmin・chmax](chmin-chmax.md) は値自身に対する操作である。これらは今回のトレイトに含めない。
- #39 では `SegTree<M: Monoid>` に `Key = usize`、`Value = M::Value` で実装する。列と同じ境界条件で、可換性や逆元は不要。単位元生成と演算が定数時間なら代入は O(log(n + 2))。木の API と実装・検証は #39 以降で扱う。
- [Fenwick 木（#43）](https://github.com/iwnevaf/competition/issues/43) の一点加算は同じ値を繰り返し足すと結果が変わるため、そのまま `set` として公開できない。可換群なら一点の現在値を求め、`op(inv(old), value)` を加えることで代入できる。現在値の取得も対数時間なら全体も対数時間。可換モノイド一般に代入は要求せず、対応の採否は #43 で決める。

## 自作の例題

以下は [自作例の検証手順](self-made-problems.md) に従う。どちらも入力は空白区切り、答えは一意で、出力をトークン列で比較する。擬似 `solve` では入力を読み取った後の処理を示す。表の `/` は改行を表す。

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

## 実装 PR での検証条件

1. **共通契約**。同じ `SetExt` 境界の関数に異なる型を渡す。メソッドと自由関数で同じ操作列を試し、各更新後に全キーの値を愚直解と比較する。長さの違いや列挙順に依存しない。比較用の列は直接添字で更新し、`set` を使わない。
   - 小さな `usize` キーと符号付き値で `Vec`・部分スライス・両 Map を比較する。未登録は比較時だけ 0 と読み、登録の有無は別に確認する。#39 の実装時にはセグメント木も加え、区間集約を確認する。
   - 真偽値で両 Set と `Vec<bool>`、回数で `CountTable` と `Vec<usize>` を比較する。所属数、総数、正のキー数は列を毎回走査して求める。乱択はシードを固定し、失敗時にシードと操作列を残す。
2. **固定ケース**。空列、長さ 1、先頭・末尾、`i == len()` と `usize::MAX` のパニック、部分スライスの外側が不変なことを確認する。両 Map の新規・上書き・0 の保持、両 Set の重複・削除・再登録、同値なキー本体の保持も調べる。非 `Clone` のキーと値、独自の `BuildHasher`、比較を実装しない値も使う。
3. **回数表**。`add`・`add_many`・`remove` と混ぜて、`count`・`total`・`distinct`・`iter`・`mode`・空判定・等値性を照合する。単一キーに `usize::MAX → usize::MAX → 1 → 0` を代入し、中間オーバーフローや差分に比例する反復を検出する。
4. **提出形**。両 Map で [Library Checker の検証手順](library-checker.md) に従い `associative_array` の公式サンプルと上限ケース（100 万操作、最適化ビルドで各 5 秒以内）を確認する。自作 2 問は全サンプルと小さな乱択を独立な愚直解で検証する。在庫の愚直解は入力に登場するキーだけを列に並べて線形探索する。
5. **自作例の上限**。20 万操作について全キーが異なる場合と同じキーの設定・解除を交互に繰り返す場合を試す。出席は `n = 200000`、在庫は 0 と 10000 を使う。各ケースの全出力を確かめ、提出形の実行はコンパイルを除き release で 5 秒、debug で 15 秒以内に終わることを確認する（提出形自体はどちらも `rustc -O`）。実装 PR に実行環境、ビルド条件、計測結果を記録する。
