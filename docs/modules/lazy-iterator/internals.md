# 遅延イテレータ

ソースは [`lazy_iterator.nim`](../../../nim/src/competition/lazy_iterator.nim)（イテレータ）と [`lambda.nim`](../../../nim/src/competition/lambda.nim)（ラムダ）にある。

Rust の `Iterator` と同じ感覚で、中間の `seq` を作らずに処理をつなげる。

```nim
let ans = a.iter.enumerate.filter((i, x) => x > k).map((i, x) => i * x).sum
```

## 考え方

- 各操作は、元のイテレータと関数を持つ小さな `object` を返すだけで、要素は計算しない。終端操作（`sum`・`collect` など）か `for` が要素を 1 つずつ引き出す。
- イテレータは値である。変数に入れられ、代入すると現在位置ごと複製される（元の要素は複製しない）。終端操作は複製に対して働くので、同じ変数から何度でも最初から回せる。Rust のように「消費済み」にはならない。`next` だけが変数そのものを進める。
- 型はつなげた順に入れ子になる（`MapIter[FilterIter[…], …]`）。利用者は型を書かず、返り値には `auto` を使う。

## 使い方の仕様

### 作る

| 呼び出し | 内容 |
|---|---|
| `x.iter` | `seq`・`array`・`openArray`・`string`・範囲・`Table`・`HashSet`・`Deque`・`Option`、ライブラリの各コレクション。`Table` は `(キー, 値)` の組 |
| `countFrom(a)` | `a, a + 1, …`（Rust の `a..`） |
| `once(x)`・`empty(T)`・`repeat(x)` | 1 個・0 個・無限個 |
| `repeatWith(() => 式)`・`fromFn(() => Option)`・`successors(first, x => Option)` | Rust と同じ |
| `a.windows(k)`・`a.chunks(k)` | 連続する区間。要素は元の列を参照する読み取り専用のビュー |

- `Table`・`HashSet`・`Deque` は順に `(キー, 値)`・要素・先頭からの要素を返す。前の 2 つの順序は不定である。
- 範囲の両端の型は、`int` と `int64` の組み合わせだけ違ってよい（`int` になる）。`Natural` などの部分範囲型は、元の型として扱う。
- `windows`・`chunks` の要素（ビュー）は、`len`・`w[i]`・`w[^1]`・`==`・`$`・`hash` を持ち、それ自身もイテレータとして使える（`w.sum`）。長さが 0 以下なら `Defect` とする。
- イテレータ自身に `iter` を呼ぶと自分を返す。値の列を受け取るライブラリの手続きは、引数に `iter` を呼んで受け取る。そのため `@[1, 2]` もイテレータも同じように渡せる。受け取ったイテレータは 1 回だけ、先頭から順に回す。ラムダの中で入力を読んでいても、Rust と同じ順に 1 回ずつ読まれる。
- 新しい型を対応させるには、`iter` を定義して既存のイテレータか、`proc next(it: var T): Option[Item]` を持つ型を返す。`next` があれば全操作を使える（`next` を持つことを表す `concept` で受け付ける）。既存のイテレータを返すときは `iterFrom` を使うと、変数は参照、一時的な値は所有になる。

  ```nim
  template iter(b: Bag): untyped = b.data.iter        # フィールドに任せる
  template iter(b: Bag): untyped = iterFrom(b, view)  # view(b) が b を参照するイテレータを返す
  ```

  `next` だけの型では `rev` を使えない。`rev` に対応させるには、両端から取り出す `iterPull`・`iterPullBack`・`iterEach` を持つカーソルを `CursorIter`（個数が分かるなら `SizedCursorIter`）に包む。どちらも、元のコレクションにある要素を複製せずに貸し、次に進めた後も要素がそこに残ることを前提とする。その場で作った値を返すカーソルを包むと、解放済みの領域を読むか二重に解放するので、代わりに `next` を定義する。例は [`sorted_table.nim`](../../../nim/src/competition/sorted_table.nim) にある。

  `iter` は `proc` ではなくテンプレートで定義する。`proc` では、引数が一時的な値かどうかを区別できず、`f(x).iter` の参照先が先に消える。`view` も、24 バイト以下の `object` が直接持つ配列を参照するならテンプレートにする。引数の写しを参照してしまうためである。

### つなげる

`map`・`filter`・`filterMap`・`flatMap`・`flatten`・`enumerate`・`zip`・`chain`・`rev`・`take`・`skip`・`takeWhile`・`skipWhile`・`mapWhile`・`stepBy`・`scan`・`inspect`・`peekable`・`cycle`

- 意味は Rust の同名メソッドに合わせる。`copied`・`cloned`・`iter_mut`・`into_iter` は不要なので作らない。
- `flatMap`・`flatten` の内側と、`zip`・`chain` の引数は、`iter` を呼べる値なら何でもよい。`flatMap(x => [x - 1, x + 1])` のように、内側に一時的な値を返せる。
- `scan` のラムダは `(st, x) => (st += x; some(st))` と書き、状態 `st` を直接書き換える。
- 個数が `high(int)` 以上の範囲では、後ろから取り出すときに長さを使う `enumerate`・`zip`・`stepBy` などの後の `rev` は `Defect` になる。範囲そのものと、`map`・`skip`・`take` を直接つなげたものは `rev` を使える。
- `stepBy` の幅が 0 以下のとき、`take`・`skip`・`nth` に負の値を渡したときは `Defect` とする。
- `chain` でつなげる列の要素は、同じ型でなければならない。
- `rev` は、後ろから取り出せるもの（範囲、列、`Deque`、`Option`、`once`、`windows`・`chunks`、それらの `map`・`filter`・`filterMap`・`inspect`・`chain`・`rev`、長さが分かるものの `enumerate`・`zip`・`take`・`skip`・`stepBy`）で使える。それ以外はコンパイルエラーにする。
- `peekable` には `peek` と `nextIf` を用意する。

### 取り出す

`next`・`first`・`collect`・`sum`・`product`・`count`・`min`・`max`・`minBy`・`maxBy`・`minByKey`・`maxByKey`・`fold`・`tryFold`・`reduce`・`forEach`・`all`・`any`・`find`・`findMap`・`position`・`last`・`nth`・`partition`・`unzip`

- `next` は `var` の変数だけに使える。`f(x).next` のように一時的な値から 1 つ取るときは、複製に対して `next` を呼ぶ `first` を使う。Rust にない名前だが、Nim では一時的な値を `var` 引数に渡せないため加える。
- `nth` も複製に対して働き、`it` を進めない。
- `collect` は `seq` を返す。`collect(HashSet)`・`collect(Table)`・`collect(Deque)`・`collect(string)` のように型を渡すと、その型で集める。長さが分かるときは先に領域を確保する。
- `collect(HashSet)`・`collect(Table)`・`collect(Deque)` には、それぞれ `std/sets`・`std/tables`・`std/deques` の `import` が要る。`collect(SortedTable)`・`collect(SortedSet)` には要らない。
- `min`・`max`・`reduce`・`find`・`last` などは `Option` を返す。元の列にある要素は、結果の 1 個だけを複製する。次の場合は、複製が増える。
  - `flatMap`・`flatten` の後の `last`・`max` 系は、候補が変わるたびに複製する。
  - 元の列と、`map` などが作った値の列を `zip`・`chain` で混ぜると、要素ごとに複製しうる（`a.iter.zip(b.iter.map(…)).last` など）。
  - `reduce`・`fold` は、ラムダが要素をそのまま返すたびに複製する。
- 同値なら `min` 系は最初、`max` 系は最後の要素を選ぶ（Rust と同じ）。
- `sum`・`product` の空の結果は `zero(T)`・`one(T)`（[代数構造](../../nim/modules.md#対応表)）。
- `tryFold` の関数は `Option` を返し、`none` で打ち切る。
- `all`・`any`・`find`・`position` は答えが決まった時点で止まり、残りの要素を計算しない。
- `for x in it:` でも回せる。`for (i, x) in it.enumerate:` のように組を分解できる。組の `for` では、`seq` のように重い成分が要素ごとに複製される。避けたいときは `forEach` を使う。

値の列に対するライブラリの操作（`prefixSums`・`compress`・`countTable`・`segmentTree` など）も、最初の引数がイテレータなのでそのままつなげられる。

### 提出例

階差のように、隣り合う要素を調べる問題（[`yes_no_sorted.nim`](../../../nim/examples/yes_no_sorted.nim)）:

```nim
import competition

proc solve(sc: Scanner) =
  let a = sc.ints(sc.nextInt)
  echo a.windows(2).all(w => w[0] <= w[1]).yesNo

solve(initScanner(stdin.readAll))
```

累積和とクエリ（[`prefix_sums_count.nim`](../../../nim/examples/prefix_sums_count.nim)）:

```nim
import competition

proc solve(sc: Scanner) =
  let (_, q) = (sc.nextInt, sc.nextInt)
  let counts = initPrefixSums(sc.nextString.iter.map(c => ord(c == 'a')), Additive[int]())
  for _ in 0 ..< q:
    let (l, r) = (sc.nextInt, sc.nextInt)
    stdout.writeLine counts.fold(l ..< r)

solve(initScanner(stdin.readAll))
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

- 外側の変数を読み書きできる。`var` 引数も使える。`return` はラムダから戻るだけで、外側の手続きからは戻らない。
- 捕捉した変数の持ち方は次のとおり。

  | 変数 | 持ち方 |
  |---|---|
  | `var` の変数・`var` 引数 | 参照 |
  | 変更しない 24 バイト以下の値（整数、小さな組、小さな配列） | 値 |
  | 変更しない `seq`・`string` | 中身を参照する（複製しない） |
  | 変更しない `ref`・クロージャ・局所的な手続き | 所有する |
  | それ以外の変更しない変数（24 バイトを超えるもの） | 参照 |
  | 外側のラムダの中で宣言した `let` | 所有する（`seq` などは捕捉のたびに 1 回複製する） |

- 本体の中で別のクロージャを作るラムダ（`a.sort(proc …)` や、局所的な手続きの定義を含むもの）と、外側の局所変数を使うテンプレートを呼び、その変数の名前がラムダに現れないものは、通常のクロージャに変換する。局所的な手続きのうち、同名の別の手続きと一緒に使うもの、`{.discardable.}` を付けたもの、`lent` を返すものを呼ぶラムダも同じである。1 回の割り当てと間接呼び出しが起きるが、書き方と結果は変わらない。

次の書き方はできない。

- ラムダの中で、引数と同じ名前の変数を宣言する（`x => (var x = x; …)`）。
- `find` での入れ子の分解（`(i, (a, b)) =>`）。`system.find` と多重定義になり、先に `std/sugar` の `=>` として解釈されるためである。`find` のために、入口から `std/sugar` の `=>` を再公開する。
- 引数の名前を `result` にする。
- `for` の見出しで、範囲から引数のない操作だけをつなげる（`for i in (0 ..< n).iter.rev:`）。Nim が `..` を繰り返し用の `iterator` と解釈し、`undeclared field: 'iter'` になる。`for i in iter(0 ..< n).rev:` と書く。
- 操作と同じ名前の変数がある場所で、その操作にラムダを渡す（`let map = …; map.iter.map(x => …)`）。`map`・`filter`・`fold`・`any`・`all`・`position`・`scan` などで起き、`A nested proc can have generic parameters only when …` というエラーになる。変数の名前を変える。
- `import competition` した後に、`system` の `once:` ブロックを使う。同じ名前の `once(x)` と衝突する。
- 2 重以上のラムダの内側で、上のクロージャへの変換が必要な書き方をする（`x => (0 .. x).iter.map(y => (…; a.sort(proc …); …))`）。`inconsistent environment type` というエラーになる。内側の処理を手続きに切り出して呼ぶ。
- 2 重以上のラムダの内側で、外側の手続きの `result` を使う。変数に入れてから使う。
- 局所的なテンプレートが使う外側の変数を、同じラムダの中で直接も使う。コンパイルエラー（`illegal capture`）になるので、テンプレートを手続きにする。

`std/sugar` を同時に `import` すると、sugar の `collect(for …)`（引数 1 つの形）はイテレータの `collect` と衝突して使えない。`collect(initHashSet()): …` のように、初期化の呼び出しを渡す形も使えない。`collect(newSeq, for …)` は使える。

### ラムダを受け取る手続きの書き方

ライブラリの手続きは、`lam(f, 引数の型…)` でラムダを関数の値に変え、`f.call(…)` で呼ぶ。`lam` に渡せるように、入口はテンプレートにする。

```nim
proc competitionFirstTrue[T, F](r: HSlice[T, T]; f: F): T = …   # f.call(m) で呼ぶ

template firstTrue[T: SomeInteger](r: HSlice[T, T]; f: untyped): T =
  competitionFirstTrue(r, lam(f, T))
```

- 引数のない関数は `lam(f)` で作り、`f.callNoArg` で呼ぶ。値を返さない関数は `lamVoid` で作る。
- 書き換える引数の型は `var T`、所有権ごと渡す引数の型は `sink T` と書く。
- 本体の最後の式は `return` で返す。`x => a.iter.max.get` のように借用を返す式で終わっても、値が複製されてから一時変数が消えるようにするためである。

### 寿命の規則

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
- 使っている間は、元の `seq` の長さを変えない。

```nim
proc multiples(k: int): auto = (0 ..< 4).iter.map(x => x * k)   # よい
proc bad(): auto =
  let a = @[1, 2, 3]
  (0 ..< 3).iter.map(i => a[i])                                 # a が先に消える
```

違反しても、`-d:release` では正しい答えが出ることがある。疑わしいときは[検証](#検証)の ASan の設定で確かめる。

## 実装方式

### 方式の比較

段階 1 の試作で比べた結果を残す。試作は削除した。

`map` などの関数の持ち方と要素の取り出し方を変えて比べた。単位はミリ秒で、3 回の最小値。

| 方式 | 範囲 `map`→`filter` | 列 `map` | 短い列 | `flatMap` |
|---|---:|---:|---:|---:|
| 手書きのループ | 65〜98 | 36〜80 | 7〜9 | 13〜15 |
| クロージャ、`next` が `Option` を返す | 248 | 144 | 76 | 364 |
| クロージャ、`next` が `bool` と `var` 引数で返す | 183 | 79 | 34 | 348 |
| クロージャ、`iterator items` を入れ子にする | 183 | 55 | 26 | 278 |
| 環境のタプルと `nimcall` のポインタ、`items` | 203 | 65 | 14 | 93 |
| 環境のタプルと直接呼び出し、`next` が `bool` と `var` 引数で返す | 50〜60 | 51〜66 | 5〜6 | 51〜57 |
| **環境のタプルと直接呼び出し、`items`（採用）** | **82〜95** | **36〜58** | **5〜6** | **13〜22** |

- 処理: 順に、`0 ..< 10^8` の `xor`→3 の倍数→`sum`、長さ 10⁶ の `seq` の `map`→`sum` を 100 回、長さ 3 の範囲の `map`→`sum` を 10⁷ 回、10⁷ 個 × 長さ 5 の `flatMap`→`sum`。
- 環境: Linux のコンテナ、Nim 2.2.4、GCC 13.3.0、[規約のコマンド](../../nim/conventions.md#コンパイル条件)。共有環境なので 1〜2 割は揺れる。手書きのループは方式ごとに測り直しており、その幅を示した。
- 差を生むのは主に直接呼び出しである。`items` が明確に効くのは `flatMap` だけなので、`next` で回す操作も十分に速くできる。

### 採用した方式

1. `map` などをテンプレートにし、マクロがラムダの本体から捕捉している変数を調べる。
2. 捕捉した変数を収めるタプル（環境）と、環境を引数に取る手続きを作る。手続きは `{.nimcall, inline.}` とする。クロージャを使わないので、ヒープの割り当てがなく、`var` 引数も捕捉できる。
3. 手続きのシンボルをコンパイル時の表（`macrocache` の `CacheSeq`）に登録し、イテレータの型にはその番号だけを持たせる。呼び出し側のマクロが番号から手続きを引くので、間接呼び出しにならず、C コンパイラがインライン化できる。手続きを `static` の型引数で渡す方法は、局所的な手続きを扱えずコンパイルできなかった。
4. 終端操作は、入れ子の `iterator items` を `for` で回す。Nim が展開した結果は手書きのループとほぼ同じ形になる。
5. 一時的な値は `ref` で所有する（`HoldIter`）。24 バイト以下の配列と `Option`、`flatMap` の内側に返した 256 バイト以下で複製の軽い配列は、参照や割り当てをせず値で持つ。

### 段階 2 で決めたこと

- **内部の取り出し方:** すべてのイテレータに、`bool` を返して `var` 引数に要素を書く `iterPull` と、`iterator iterEach` の両方を用意した。公開する `next` は `iterPull` の結果を `Option` に包む。`for` と終端操作は `iterEach` を使う。ただし、値を持ち出す `collect`・`max`・`find` などは、要素を貸せない列では `iterPull` で回して所有権ごと受け取る。
- **専用の `iterEach` を書かないもの:** 計測で差が出にくいか、状態の都合で単純に書けない `rev`・`stepBy`・`peekable`・`fromFn`・`successors`・`Table` と、利用者の型は、`iterPull` を繰り返すだけにした。`zip` は左を `iterEach`、右を `iterPull` で回す。`flatMap` は外側を `iterPull`、内側を `iterEach` で回す。`yield` を 1 か所にできるので、入れ子にしてもループの本体が複製されない。`chain` だけは `yield` が 2 か所ある。
- **終端操作のラムダをその場に展開しない:** `fold` は手続きのままで手書きのループと同じ速さだった（比 1.01）。展開すると `return` の意味が変わるため、すべて手続きにそろえた。
- **貸し出し:** `iterPull` は、元の列にある要素を複製せず、所有しない変数にビット単位で写して貸す。`map` のように新しい値を作るものは所有権ごと渡す。どちらかは型で決まる（`iterLends`）。`enumerate`・`zip` が作る組も同じ方法で、`seq` などの成分を複製しない。貸した要素は、次に進めるまで有効である。
- **`flatMap` を途中で止めたとき:** `next` で進めたイテレータは、内側がラムダの引数を参照したまま複製や移動をされる。引数が 24 バイトを超えるか、所有権を持つ値なら、`ref` に入れて共有する。`for` と終端操作ではこの割り当ては起きない。
- **内側のラムダ:** 外側の環境は捕捉せず、捕捉済みの値を 1 つずつ写す。環境への参照は、イテレータを移動すると無効になるためである。
- **標準ライブラリへの依存:** `Table`・`HashSet`・`Deque` は、`std/importutils` の `privateAccess` で内部の配列を直接読む。Nim の版を上げるときは、テストで確かめる。
- **速い読み飛ばし:** 範囲と列に対する `skip`・`stepBy`・`nth` は、`rev`・`enumerate`・`take`・`skip` を挟んでも要素数によらず進む。`map`・`filter` などを挟むと、1 つずつ進める。

### 計測

単位はミリ秒。手書きのループと交互に 7 回測り、中央値と比の中央値を示す。[計測コード](../../../nim/tests/iterator_bench.nim)

範囲は 3000 万個、「短い列」と `flatMap` は 3000 万回 × 長さ 3・5、`fold` は 3000 万個、列は長さ 10⁶ を 60 回（`chain` は 2 列を 30 回、`collect` は 20 回）である。段階 1 の表とは入力の大きさが違うので、比だけを比べる。

| 処理 | 手書き | 遅延 | 比 |
|---|---:|---:|---:|
| 範囲 `map`→`filter` | 20.5 | 25.8 | 1.27 |
| 列 `map` | 22.1 | 24.2 | 1.08 |
| 短い列 | 23.6 | 19.6 | 0.83 |
| `flatMap` | 39.3 | 39.1 | 1.00 |
| `zip` | 42.0 | 57.9 | 1.38 |
| `rev` | 64.7 | 81.4 | 1.26 |
| `enumerate` | 34.1 | 40.2 | 1.18 |
| `peekable` | 54.6 | 187.1 | 3.43 |
| `skip`→`stepBy` | 18.7 | 17.5 | 0.93 |
| `chain` | 24.5 | 24.5 | 1.00 |
| `fold` | 34.0 | 33.4 | 0.98 |
| `max` | 33.8 | 33.4 | 0.99 |
| `any` | 18.4 | 18.4 | 1.00 |
| `collect` | 36.8 | 37.2 | 1.00 |

- 上の 4 つは、比が 1.5 を超えるとテストが失敗する。ほかは記録だけである。
- 範囲の `map`→`filter` の比は、関係のないコードを変えただけで 0.8〜1.35 の間で動く。手書きのループの側も 2 割ほど動く。`--passC:-falign-loops=64 --passC:-falign-jumps=32` でループの位置をそろえると、比は 0.96〜1.04 になる。`enumerate` は同じビルドでも 1.1〜1.5 の間で揺れる。
- `peekable` は `next`・`nextIf` で 1 つずつ取り出す使い方で、`Option` に包む分だけ遅い（比は 2.4〜3.4 で揺れる）。1 要素あたり約 3 ナノ秒である。
- 1 つの手続きに多くのチェーンを詰め込むと、GCC がインライン化を打ち切り、短い列や `flatMap` が 4〜7 倍遅くなることがある。計測は項目ごとに手続きを分けた。
- 環境: Linux のコンテナ、Nim 2.2.4、GCC 13.3.0、Intel Xeon 2.30 GHz（4 コア）、[規約のコマンド](../../nim/conventions.md#コンパイル条件)。共有環境なので 1〜3 割は揺れる。

コンパイル時間（`nim check`）は、`import` だけで 0.47 秒、5 重の入れ子で 0.51 秒、8 重で 1.20 秒、3 段のチェーン 40 個で 0.63 秒だった。入れ子の深さに対して指数的に増える。

### 落とし穴

- `flatMap` のラムダの引数を参照で捕捉すると、手続きを抜けた後のスタックを読み、誤った答えになった。小さい値を値で持つ規則はこのためにある。
- `seq`・`string` を持つフィールドには `{.cursor.}` を付ける。付けないと複製が起きる。ただし中身を所有しないので、`ref`・クロージャ・ラムダの中の `let` に付けると、解放後の参照になる。
- 24 バイトを超える要素を分解して局所変数に入れると、`flatMap` がその局所変数を参照してしまい、誤った答えになった。大きい成分は、引数の中を直接指す名前として束縛する。
- 手続きに `static inline` を指定すると、別のモジュールから実体化したときにリンクできない。
- `filter` の `items` は `lent` で返す。値で返すと、`seq[seq[T]]` の中身が複製される。
- 入れ子のラムダで捕捉した値の名前は、展開した後に解決する。名前を一意にし、`mixin` を付ける必要がある。
- `for (i, x) in it` のように組を分解する `for` は、`lent` で返す `iterator` ではコンパイラが異常終了する（Nim 2.2.4）。`items` は、組だけ値で返す。
- 局所的な手続きの型を `ByOwn[typeof(f(x))]` のように型引数へ直接書くと、C のコンパイルエラーになる。先に `type P = typeof(f(x))` で名前を付ける。
- `A | B` の型クラスは、`A` に合っても `B` の `concept` を調べる。`(not A) and B` と書くと、調べずに済む。3 段のチェーン 40 個の `nim check` が約 2 秒から 0.7 秒になった。
- `result = f(move(result), x)` は、総称関数の実体化のしかたによって、移動済みの値を二重に解放するコードになる。結果をいったん別の変数に受ける。
- 局所的な手続きを環境から呼ぶと、手続き型の値の呼び出しになる。`{.discardable.}` と多重定義が効かず、`lent` を返すものは実行時に落ちるので、これらはクロージャに切り替える。
- クロージャに切り替えた手続きの戻り値の型は、`void` でも `typeof(f(…))` と書く。`void` と直接書くと、環境の変数が宣言されない C のコードになる。
- 本体の途中に `return` を含む式は、そのまま `return` に渡せない。いったん `let` に受けてから返す。
- 手続きの本体を `block: 式` にすると、式が `lent` を返すとき（`some(x).get` など）、ブロックの一時変数が消えた後にその中身を読み、誤った答えになる。`block` の中で `return` する。
- マクロの `static bool` 引数に `newLit(true)` を渡すと、中では偽になる。`static int` で渡す。
- `var` の変数や、テンプレートが作る変数の宣言には、`PragmaExpr` に包まれた形がある。

## 検証

```sh
nim r nim/tests/run.nim          # nim c と nim cpp の release ビルド
nim r nim/tests/run.nim asan     # ASan・UBSan 付き
nim r nim/tests/run.nim check    # nim check で警告が出ないことを確かめる
nim r nim/tests/submission.nim   # 提出例を展開し、サンプルで確かめる
nim cpp -r -d:release --opt:speed --multimethods:on --path:nim/src -o:/tmp/iterator_bench nim/tests/iterator_bench.nim
```

| ファイル | 内容 |
|---|---|
| `iterator_ops.nim` | 各操作の固定ケース、呼び出しの順序と回数、途中まで進めたイテレータの代入、`next` を持つ自作の型、コンパイルエラーになるべき `rev` |
| `iterator_lambda.nim` | ラムダの書き方、捕捉、入れ子、別モジュールの総称関数、寿命 |
| `iterator_copies.nim` | 要素を複製した回数 |
| `iterator_random.nim`・`iterator_random_nested.nim` | 操作を無作為に組み合わせ、`seq` を使った愚直解と比べる（各 10,000 回、シード固定） |
| `iterator_bench.nim` | 手書きのループとの比較。1.5 倍以内の判定はここだけで行い、`run.nim` には含めない |
| `submission.nim` | すべての[提出例](../../../nim/examples)。サンプルは Rust 版の `tests/problems/` を共用する |

### 検証条件

固定ケースと乱択で、手書きのループまたは `seq` を使った愚直解と比べる。乱択は `nim c` に `-d:useMalloc --passC:-fsanitize=address,undefined --passL:-fsanitize=address,undefined` を付けた状態でも実行する。

- 作る: 空、1 個、空の範囲、`string`、`Table`、`Option`、一時的な値と変数の両方。無限のものは `take` と組み合わせる。
- つなげる: 各操作を単独で、また 2〜3 個を無作為に組み合わせて。`take(0)`、長さを超える `take`・`skip`、長さの違う `zip`、内側が空の `flatMap`。
- 遅延: 関数の呼び出し回数と順序が Rust と同じになる。`any`・`find`・`take` の後の要素では呼ばれない。
- 複製: 途中まで進めたイテレータを代入しても、互いに影響しない。
- `min`・`max` 系の同値の選び方と、空の列。
- ラムダ: 上の表の書き方すべて。捕捉するものは、`let`・`var`・`var` 引数・`openArray`・`var openArray`・グローバル変数・`for` の変数・`except … as e`、24 バイト以下と超えるもの、`seq`・`string`・`Table`・`ref`・クロージャ・局所的な再帰手続き。本体に `sort(proc …)` や文字列の書式化を含むもの。総称関数を複数の型で実体化した場合、3 重の入れ子、別モジュールの総称関数の中で使い、さらに別のモジュールから実体化した場合。
- 寿命: 「返してよい」としたものがすべて ASan で通る。24 バイトを超える要素の分解と `flatMap` の組み合わせを含む。
- 複製の回数: 代入時の処理を数える型を要素にして、`seq[seq[T]]` の `filter`・`map`・`enumerate`・`zip` と、一時的な値から作ったイテレータの代入で、要素を複製しない。
- 受け取る側: 値の列を受け取る手続きが、副作用のあるイテレータを 1 回だけ回す。
- `std/sugar`・`sequtils`・`strutils`・`algorithm`・`math`・`tables`・`sets`・`options` を同時に `import` しても使える。
- 自作のコレクションに `iter` と `next` を定義すると、全操作が使える。
- 速度: 上の 4 つの計測で、手書きのループと交互に複数回測った比の中央値が、それぞれ 1.5 以内に収まる。`zip`・`rev`・`peekable` も計測し、結果を記録する。
