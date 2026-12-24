# 遅延イテレータ（Nim）

Rust の `Iterator` と同じ感覚で、列の処理をつなげて書く。途中の `seq` を作らないので、手書きのループに近い速さで動く。

**使い分け:** Nim 版だけのモジュールである。Rust では標準の `Iterator` を使う。Nim の標準にある `sequtils` の `map`・`filter` は、つなげるたびに新しい `seq` を作る。ライブラリの操作のうち、値の列を受け取るもの（`prefixSums`・`countTable`・`segmentTree` など）は、このイテレータをそのまま受け取る。

- ソース: [Nim（`lazy_iterator`）](../../../nim/src/competition/lazy_iterator.nim) · [Nim（`lambda`）](../../../nim/src/competition/lambda.nim)
- 内部: [正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [昇順かどうかの判定](../../examples/yes_no_sorted.md) | `windows`・`all` |
| [文字の出現回数](../../examples/prefix_sums_count.md) | `iter`・`map` |
| [条件を満たす最初の位置](../../examples/first_index_or_minus_one.md) | `position` |
| [値の位置の照会](../../examples/queries_or_minus_one.md) | `map`・`position`・`collect` |
| [8 近傍の地雷の数](../../examples/grid_mine_count.md) | `filter`・`count` |

```nim
import competition

let a = @[3, 1, 4, 1, 5]

# 添字が偶数の要素の和
doAssert a.iter.enumerate.filter((i, x) => i mod 2 == 0).map((i, x) => x).sum == 12
# 隣り合う要素の差
doAssert a.windows(2).map(w => w[1] - w[0]).collect == @[-2, 3, -3, 4]
# 4 以上の最初の要素の位置
doAssert a.iter.position(x => x >= 4) == some(2)

for (i, x) in a.iter.enumerate.take(2):
  doAssert a[i] == x
```

## 状態

イテレータ `it` は、列 $(x_0, x_1, \dots)$ を表す。長さを $n$ とし、終わらない列では $n = \infty$ とする。

- つなげる操作は、新しい列を表すイテレータを返すだけで、要素は計算しない。`for` で回すか、結果を取り出す操作を呼んだときに、先頭から 1 つずつ計算する。
- イテレータは値である。変数に入れて代入すると、現在の位置ごと複製される。
- 結果を取り出す操作は、複製に対して働く。同じ変数から何度でも、残りの最初から回せる。`next`・`nextIf`・`peek` だけが変数そのものを変える。
- 操作の多くはテンプレートなので、シグネチャは載せず、呼び出し方と結果で定義する。
- 型は長くなるので書かない。変数は `let`・`var` で受け、手続きの戻り値には `auto` を使う。

## 作る

| 呼び出し | 表す列 |
|---|---|
| `a.iter` | `a` の要素。使えるのは `seq`・`array`・`string`・`openArray`・範囲・`Option`・`Table`・`HashSet`・`Deque` と、ライブラリの各コレクション |
| `a.windows(k)`（`a` は `seq`・`array`・`string`・`openArray` と、`windows`・`chunks` の区間） | 長さ $k$ の連続する区間 $(a_i, \dots, a_{i+k-1})$ を、 $i = 0, 1, \dots$ の順に。 $k$ が長さを超えるなら空 |
| `a.chunks(k)` | 先頭から長さ $k$ ごとに区切った区間。最後の区間は短いことがある |
| `countFrom(s)` | $s, s + 1, s + 2, \dots$ （終わらない） |
| `once(x)`・`empty(T)`・`repeat(x)` | $x$ だけ・要素なし・ $x$ が終わらずに続く列 |
| `repeatWith(() => 式)` | 式を毎回計算した値が、終わらずに続く列 |
| `fromFn(() => 式)` | 式の値が `some(x)` の間は $x$ を並べ、`none` になったら終わる列 |
| `successors(first, x => 式)` | `first` が `some(x_0)` のとき、 $x_0$ から始め、直前の値から次の値を `some` で作る列。`none` になったら終わる |

- 範囲は `(0 ..< n).iter` と書く。始端が終端より大きければ空になる。両端は同じ型にする（`int` と `int64` だけは混ぜられる）。符号なし整数の `0'u64 ..< 0'u64` は空にならないので、空になりうる範囲は `int` で書く（[規約](../../nim/conventions.md#範囲)）。
- `Table` は `(キー, 値)` の組を返す。`Table` と `HashSet` の順序は決まっていない。
- `windows`・`chunks` の区間は、元の列を参照する読み取り専用のビューである。`w.len`・`w[i]`・`w[^1]`・`==`・`$`・`hash` を使え、`w.sum` のようにイテレータとしても使える。 $k \le 0$ なら `Defect`。

## つなげる

元の列を $(x_0, x_1, \dots)$ とする。関数 `f` は[ラムダ](#ラムダ)で書く。

| 呼び出し | 表す列 |
|---|---|
| `it.map(f)` | $f(x_0), f(x_1), \dots$ |
| `it.filter(f)` | $f(x_i)$ が真の $x_i$ だけ |
| `it.filterMap(f)` | $f(x_i)$ が `some(y)` のときの $y$ だけ |
| `it.flatMap(f)` | 列 $f(x_0), f(x_1), \dots$ をつなげた列 |
| `it.flatten` | 列 $x_0, x_1, \dots$ をつなげた列 |
| `it.enumerate` | $(0, x_0), (1, x_1), \dots$ |
| `it.zip(b)` | $(x_0, b_0), (x_1, b_1), \dots$ 。短いほうで終わる |
| `it.chain(b)` | $x$ をすべて並べた後に $b$ を並べた列 |
| `it.rev` | 逆順の列 |
| `it.take(k)`・`it.skip(k)` | 先頭の $k$ 個まで・先頭の $k$ 個を除いた残り |
| `it.takeWhile(f)`・`it.skipWhile(f)` | $f$ が初めて偽になる直前まで・そこから後 |
| `it.mapWhile(f)` | $f(x_i)$ が `some(y)` の間の $y$ 。`none` になったら終わる |
| `it.stepBy(k)` | $x_0, x_k, x_{2k}, \dots$ |
| `it.scan(init, f)` | 状態 $s$ を `init` で始め、 $f(s, x_i)$ が `some(y)` の間の $y$ 。`(s, x) => (s += x; some(s))` のように $s$ を書き換えられる |
| `it.inspect(f)` | 元と同じ列。要素を取り出すたびに $f(x_i)$ を呼ぶ |
| `it.cycle` | 列を終わらずに繰り返す。空なら空 |
| `it.peekable` | 元と同じ列。`peek` と `nextIf` を使えるようになる |

- `zip`・`chain` の引数と、`flatMap`・`flatten` の内側には、`iter` を呼べる値なら何でも渡せる。`chain` でつなげる列の要素は、同じ型でなければならない。
- `take`・`skip` に負の値、`stepBy` に $0$ 以下の値を渡すと `Defect` になる。
- **`rev` を使える列:** 範囲、`seq` などの列、`Deque`、`Option`、[`SortedTable`・`SortedSet`](../sorted-table/README.md)、`once`、`windows`・`chunks` と、それらに `map`・`filter`・`filterMap`・`inspect`・`chain`・`rev` をつなげたもの。長さが分かるものは、`enumerate`・`zip`・`take`・`skip`・`stepBy` の後でも使える。それ以外ではコンパイルエラーになる。個数が `high(int)` 以上の範囲では、`enumerate`・`zip`・`stepBy` などの後の `rev` は `Defect` になる。
- `mapWhile`・`scan` は、`none` になった後も `next` を呼び続けると、残りの要素を処理する（`takeWhile` は終わったままになる）。`for` や結果を取り出す操作では、`none` で終わる。
- **計算量:** 作る操作は $O(1)$ 。回す時間は、返す要素の個数ではなく、元の列から調べる要素の個数で決まる。調べる要素 1 つにつき、つなげた操作の数に比例する時間がかかる（ラムダの計算は別）。範囲と `seq` などの列に対する `skip`・`stepBy` は、飛ばす個数によらず $O(1)$ で進む。`map`・`filter` などの後では、1 つずつ進める。`filter` などは、条件に合う要素まで進める。

## 結果を取り出す

最後まで回す操作を終わらない列に使うと、実行が終わらない。先に `take` などで区切る。

| 呼び出し | 返す値 | 空のとき |
|---|---|---|
| `it.collect` | $(x_0, \dots, x_{n-1})$ の `seq` | 空の `seq` |
| `it.collect(C)` | 要素を集めた `C` 。`HashSet`・`Table`・`Deque`・`string`・`SortedSet`・`SortedTable` | 空の `C` |
| `it.sum`・`it.product` | $\sum x_i$ ・ $\prod x_i$ | `zero(T)`・`one(T)` |
| `it.count` | $n$ | $0$ |
| `it.min`・`it.max` | 最小・最大の要素 | `none` |
| `it.minByKey(f)`・`it.maxByKey(f)` | $f(x_i)$ が最小・最大の $x_i$ | `none` |
| `it.minBy(f)`・`it.maxBy(f)` | 比較関数 `(a, b) => cmp(a, b)` で最小・最大の要素 | `none` |
| `it.fold(init, f)` | $s_0 = \mathrm{init}$ 、 $s_{i+1} = f(s_i, x_i)$ としたときの $s_n$ | `init` |
| `it.tryFold(init, f)` | `fold` と同じで、 $f$ が `none` を返したら打ち切って `none`。最後まで進めば `some(s_n)` | `some(init)` |
| `it.reduce(f)` | $x_0$ を初期値として、残りを `fold` した値 | `none` |
| `it.all(f)`・`it.any(f)` | すべての $x_i$ で $f$ が真か・ある $x_i$ で真か | `true`・`false` |
| `it.find(f)`・`it.position(f)` | $f$ が真になる最初の $x_i$ ・その $i$ 。なければ `none` | `none` |
| `it.findMap(f)` | $f(x_i)$ のうち最初の `some`。なければ `none` | `none` |
| `it.first`・`it.last`・`it.nth(i)` | $x_0$ ・ $x_{n-1}$ ・ $x_i$ 。なければ `none` | `none` |
| `it.partition(f)` | $f$ が真の要素の `seq` と、偽の要素の `seq` の組 | 空の `seq` の組 |
| `it.unzip` | 組 $(y_i, z_i)$ の列から、 $y$ の `seq` と $z$ の `seq` の組 | 空の `seq` の組 |
| `it.forEach(f)` | なし。各要素について $f(x_i)$ を実行する | |

- `min`・`max` などと `find`・`first` などは、結果を `some` に入れて返す。
- 同じ値が複数あるとき、`min` 系は最初、`max` 系は最後の要素を選ぶ。
- `all`・`any`・`find`・`findMap`・`position` は、答えが決まったら残りの要素を計算しない。
- `nth(i)` は、 $i < 0$ なら `Defect` になる。
- **計算量:** 元の列から調べる要素の個数を $m$ として、どの操作も $O(m)$ 。最後まで回す操作では、結果が空でも、元の列の全要素を調べる。途中で打ち切る操作では、答えが決まるまでに調べた個数になる。`nth(i)` は、範囲や `seq` などの列に直接使えば $O(1)$ で、`filter` の後では条件に合う $i + 1$ 個目まで調べる。集める要素の個数を $n$ として、ハッシュ表への `collect` は期待 $O(n)$ 、`SortedSet`・`SortedTable` へは $O(n \log n)$ の時間が加わる。
- `collect(HashSet)`・`collect(Table)`・`collect(Deque)` には、それぞれ `std/sets`・`std/tables`・`std/deques` の `import` が要る。`collect(Table)` は組の列を集め、同じキーでは後の値が残る。
- `for (i, x) in it.enumerate:` のように回せる。`seq` のような重い値を持つ組を `for` で分解すると、要素ごとに複製する。避けたいときは `forEach` を使う。

## 1 つずつ進める

`it` は `var` の変数でなければならない。

| 呼び出し | 返す値 | `it` の変化 |
|---|---|---|
| `it.next` | 次の要素。なければ `none` | 1 つ進む |
| `it.peek`（`peekable` の後） | 次の要素。なければ `none` | 進まない |
| `it.nextIf(f)`（`peekable` の後） | 次の要素 $x$ があり $f(x)$ が真なら `some(x)`、そうでなければ `none` | `some` のときだけ 1 つ進む |

```nim
var it = @[1, 2, 5].iter.peekable
doAssert it.next == some(1)
doAssert it.peek == some(2)
doAssert it.nextIf(x => x > 3) == none(int)
doAssert it.nextIf(x => x < 3) == some(2)
doAssert it.collect == @[5]
```

## ラムダ

ラムダは `x => 式` と書く。`std/sugar` の `import` は要らない。

| 書き方 | 意味 |
|---|---|
| `x => x + 1` | 引数 1 つ |
| `(i, x) => i * x` | 要素のタプルを分解する |
| `(i, (a, b)) => a + b`・`(_, x) => x` | 入れ子の分解と、使わない値 |
| `(acc, x) => acc + x` | `fold` など引数が 2 つのもの。`(acc, (i, x)) =>` も書ける |
| `x => (let y = f(x); y * y)` | 複数の文。`if`・`case`・`for` を含む本体も `( )` で囲む |
| `f` | 関数名やクロージャの変数をそのまま渡す。引数が 2 つの操作では `f(acc, x)` として呼ぶ（`fold(0, max)`） |

外側の変数を読み書きでき、`var` 引数も使える。`return` はラムダから戻るだけで、外側の手続きからは戻らない。

次の書き方はできない。

- ラムダの中で、引数と同じ名前の変数を宣言する（`x => (var x = x; …)`）。
- `find` での入れ子の分解（`(i, (a, b)) =>`）。`system.find` と多重定義になり、先に `std/sugar` の `=>` として解釈されるためである。`find` のために、入口から `std/sugar` の `=>` を再公開する。
- 引数の名前を `result` にする。
- `for` の見出しで、範囲から引数のない操作だけをつなげる（`for i in (0 ..< n).iter.rev:`）。Nim が `..` を繰り返し用の `iterator` と解釈し、`undeclared field: 'iter'` になる。`for i in iter(0 ..< n).rev:` と書く。
- 操作と同じ名前の変数がある場所で、その操作にラムダを渡す（`let map = …; map.iter.map(x => …)`）。`map`・`filter`・`fold`・`any`・`all`・`position`・`scan` などで起き、`A nested proc can have generic parameters only when …` というエラーになる。変数の名前を変える。
- `import competition` した後に、`system` の `once:` ブロックを使う。同じ名前の `once(x)` と衝突する。
- 2 重以上のラムダの内側で、本体で別のクロージャを作る（`x => (0 .. x).iter.map(y => (…; a.sort(proc …); …))`）。`inconsistent environment type` というエラーになる。内側の処理を手続きに切り出して呼ぶ。
- 2 重以上のラムダの内側で、外側の手続きの `result` を使う。変数に入れてから使う。
- 同じ名前で多重定義した局所的な手続きのうち、一方だけをラムダの中で呼ぶ。`ambiguous identifier` というエラーになる。手続きの名前を変える。
- 局所的なテンプレートが使う外側の変数を、同じラムダの中で直接も使う。コンパイルエラー（`illegal capture`）になるので、テンプレートを手続きにする。

`std/sugar` を同時に `import` すると、sugar の `collect(for …)`（引数 1 つの形）はイテレータの `collect` と衝突して使えない。`collect(initHashSet()): …` のように、初期化の呼び出しを渡す形も使えない。`collect(newSeq, for …)` は使える。

## 守ること

コンパイラは借用を検査しないので、次を守る。破ると不正なメモリアクセスになりうる。

- **イテレータは、参照している変数より長く使わない。** `iter` は、変数なら参照し、`f(x).iter` のような一時的な値なら所有する。例外として、24 バイト以下の配列と `Option` は変数でも値で持つので、後から変数を書き換えても反映されない。
- **イテレータを使い終えるまで、元の変数を別の変数に代入したり `sink` 引数に渡したりしない。** その変数の最後の使用なら、Nim は複製せずに中身を移動するので、イテレータの参照先がなくなる。`let it = a.iter; var b = a; b.add 1; it.sum` は壊れる。1 つの式の中で使い切る `a.iter.fold(a, …)` は問題ない。
- **手続きからは、その手続きの局所変数を参照するイテレータを返さない。** 元の列だけでなく、捕捉した変数にも当てはまる。返してよいのは、範囲・一時的な値・引数の `seq` から作り、捕捉するものが次だけの場合である。
  - 整数や小さな組など、ヒープを使わない 24 バイト以下の変更しない変数
  - `ref`・クロージャ
  - 引数で受けた `seq`・`string`（呼び出し元の変数が生きている間だけ使える）
- `flatMap` のラムダが返すイテレータでは、上に加えて、ラムダの引数とラムダの中で宣言した `let` も捕捉してよい。捕捉ではなく `iter` で参照するのは許されない。`x => (let t = f(x); t.iter)` ではなく `x => f(x).iter` と書く。
- 一時的な値から作った `windows`・`chunks` の要素（ビュー）は、イテレータより長く使わない。`f(x).windows(2).collect` の結果は使えない。
- 一時的な値から借りたもの（`f(x).get.iter`、`{1: @[2]}.toTable[1].iter`）は、変数と区別できない。先に `let` に入れる。
- **使い終えるまで、元のコレクションを変更しない。** `seq` の長さを変えること、`Table`・`HashSet`・`Deque`・`SortedTable`・`SortedSet`・`SortedCountTable` への追加・削除・`clear`、変数への別の値の代入が当てはまる。`entries` で回すときも同じである。走査しながら更新するには、先に `let keys = t.iter.map((k, _) => k).collect` のように必要なものを取り出し、その列を回す。

```nim
proc multiples(k: int): auto = (0 ..< 4).iter.map(x => x * k)   # よい
proc bad(): auto =
  let a = @[1, 2, 3]
  (0 ..< 3).iter.map(i => a[i])                                 # a が先に消える
```

違反しても、`-d:release` では正しい答えが出ることがある。疑わしいときは[ASan を使う検証](internals.md#検証の方法と結果)で確かめる。

## 自作の型への対応

自作のコレクションに `iter` を定義すると、上の操作をすべて使える。

新しい型を対応させるには、`iter` を定義して既存のイテレータか、`proc next(it: var T): Option[Item]` を持つ型を返す。`next` があれば全操作を使える（`next` を持つことを表す `concept` で受け付ける）。既存のイテレータを返すときは `iterFrom` を使うと、変数は参照、一時的な値は所有になる。

```nim
template iter(b: Bag): untyped = b.data.iter        # フィールドに任せる
template iter(b: Bag): untyped = iterFrom(b, view)  # view(b) が b を参照するイテレータを返す
```

`next` だけの型では `rev` を使えない。`rev` に対応させるには、両端から取り出す `iterPull`・`iterPullBack`・`iterEach` を持つカーソルを `CursorIter`（個数が分かるなら `SizedCursorIter`）に包む。どちらも、元のコレクションにある要素を複製せずに貸し、次に進めた後も要素がそこに残ることを前提とする。その場で作った値を返すカーソルを包むと、解放済みの領域を読むか二重に解放するので、代わりに `next` を定義する。例は [`sorted_table.nim`](../../../nim/src/competition/sorted_table.nim) にある。

`iter` は `proc` ではなくテンプレートで定義する。`proc` では、引数が一時的な値かどうかを区別できず、`f(x).iter` の参照先が先に消える。`view` も、24 バイト以下の `object` が直接持つ配列を参照するならテンプレートにする。引数の写しを参照してしまうためである。

自作の手続きでラムダを受け取る方法は、[内部の文書](internals.md#ラムダを受け取る手続き)にある。
