import competition/integer
import std/hashes
import std/options

type
  Rational*[T: SomeSignedInt] = object
    ## いつも既約で、分母が正の分数。同じ数の表し方が 1 つに決まるので、`Table` のキーにできる。
    ##
    ## - `initRational(a, b)`: `a / b`。`b = 0` なら `Defect`
    ## - `n.toRational`: 整数 `n`
    ## - `x + y`・`x - y`・`x * y`・`x / y`: 四則。右辺は整数でもよい。`O(log)`
    ## - `x < y`・`x == y`: 数としての比較。`O(1)`
    ## - `x.numer`・`x.denom`: 既約の分子・分母（分母は正）
    ## - `x.floor`・`x.ceil`・`x.abs`・`x.recip`: 切り捨て・切り上げ・絶対値・逆数
    ##
    ## `var` で宣言しただけの値は 0/1。結果の分子・分母が `T` に収まれば正しく、収まらなければ `-d:danger` でも `Defect`。
    ## `low(T)` は分子・分母に使えない。`$` は `a/b` の形で、整数でも分母を付ける。
    ## 比較やソートだけなら、約分しない `LazyRational` でもよい。
    ##
    ## ```nim
    ## let x = initRational(1, 2) + initRational(1, 6)
    ## doAssert (x.numer, x.denom) == (2, 3)
    ## doAssert x + 1 == initRational(5, 3)
    ## ```
    num, denLess1: T
  LazyRational*[T: SomeSignedInt] = object
    ## 分母が正の分数。約分は `reduce` と `toRational` のときだけ行うので、作るのも四則も比較も `O(1)`。
    ##
    ## 使い方は `Rational` と同じで、`initLazyRational(a, b)` か `n.toLazyRational` で作る。
    ## `numer`・`denom` は既約とは限らない。`==` と大小は数として比べ（`2/4 == 1/2`）、桁あふれしない。
    ## 四則は、公式どおりの分子・分母が `T` に収まらなければ `-d:danger` でも `Defect`。演算を重ねると分母が積で増えるので、
    ## 和を重ねるなら `Rational` を使う。`var` で宣言しただけの値は 0/1。`low(T)` は分子・分母に使えない。
    ## `Table` のキーには使えない。`toRational` した値を使う。
    ##
    ## ```nim
    ## doAssert initLazyRational(1, 3) < initLazyRational(2, 5)
    ## doAssert initLazyRational(2, 4) == initLazyRational(1, 2)
    ## ```
    num, denLess1: T

proc competitionDotDiv(a, b, c, d, q: int64): int64 {.inline.} =
  var (a, b, c, d, q) = (a, b, c, d, q)
  var fits: bool
  {.emit: ["__int128 competitionT = ((__int128)", a, " * ", b, " + (__int128)", c, " * ", d, ") / ", q, "; ",
    fits, " = competitionT >= -9223372036854775807LL && competitionT <= 9223372036854775807LL; ",
    result, " = ", fits, " ? (NI64)competitionT : 0;"].}
  doAssert fits, "有理数の分子か分母が桁あふれした"

proc competitionDotMod(a, b, c, d, q: int64): int64 {.inline.} =
  var (a, b, c, d, q) = (a, b, c, d, q)
  {.emit: [result, " = (NI64)(((__int128)", a, " * ", b, " + (__int128)", c, " * ", d, ") % ", q, ");"].}

proc competitionCompareProducts(a, b, c, d: int64): int {.inline.} =
  var (a, b, c, d) = (a, b, c, d)
  {.emit: ["__int128 competitionX = (__int128)", a, " * ", b, ", competitionY = (__int128)", c, " * ", d, "; ",
    result, " = (competitionX > competitionY) - (competitionX < competitionY);"].}

proc competitionRaw[T](R: typedesc; num, den: T): R {.inline.} =
  R(num: num, denLess1: den - 1)

proc competitionNarrow[T](R: typedesc; t: typedesc[T]; num, den: int64): R {.inline.} =
  doAssert num > int64(low(T)) and num <= int64(high(T)) and den <= int64(high(T)),
    "有理数の分子か分母が桁あふれした"
  competitionRaw(R, T(num), T(den))

template competitionNeedsInteger(T: typedesc) =
  when T is system.range: {.error: "有理数の分子と分母は、範囲型から元の整数型に変換して渡す".}

proc competitionWithSign[T](R: typedesc; num, den: T): R {.inline.} =
  doAssert num > low(T) and den > low(T), "有理数の分子と分母に型の最小値は使えない"
  if den < 0: competitionRaw(R, -num, -den) else: competitionRaw(R, num, den)

proc checkedRational*[T: SomeSignedInt](num, den: T): Option[Rational[T]] =
  ## 分数 `num / den` を既約にして `some` で返す。`den = 0` なら `none`。`O(log)`。
  competitionNeedsInteger(T)
  if den != 0:
    let x = competitionWithSign(Rational[T], num, den)
    let g = gcd(x.num, x.denLess1 + 1)
    result = some(competitionRaw(Rational[T], x.num div g, (x.denLess1 + 1) div g))

proc initRational*[T: SomeSignedInt](num, den: T): Rational[T] =
  ## 分数 `num / den` を既約にして返す。`den < 0` でもよい。`den = 0` なら `Defect`。`O(log)`。
  competitionNeedsInteger(T)
  let x = checkedRational(num, den)
  doAssert x.isSome, "有理数の分母が 0"
  x.unsafeGet

proc checkedLazyRational*[T: SomeSignedInt](num, den: T): Option[LazyRational[T]] {.inline.} =
  ## 分数 `num / den` を、約分せずに `some` で返す。`den = 0` なら `none`。`O(1)`。
  competitionNeedsInteger(T)
  if den != 0: result = some(competitionWithSign(LazyRational[T], num, den))

proc initLazyRational*[T: SomeSignedInt](num, den: T): LazyRational[T] {.inline.} =
  ## 分数 `num / den` を、約分せずに返す。`den < 0` なら分子・分母の符号を反転する。`den = 0` なら `Defect`。`O(1)`。
  competitionNeedsInteger(T)
  doAssert den != 0, "有理数の分母が 0"
  competitionWithSign(LazyRational[T], num, den)

proc toRational*[T: SomeSignedInt](n: T): Rational[T] {.inline.} =
  ## 整数 `n` を表す分数 `n / 1` を返す。`O(1)`。
  competitionNeedsInteger(T)
  competitionWithSign(Rational[T], n, T(1))

proc toLazyRational*[T: SomeSignedInt](n: T): LazyRational[T] {.inline.} =
  ## 整数 `n` を表す分数 `n / 1` を返す。`O(1)`。
  competitionNeedsInteger(T)
  competitionWithSign(LazyRational[T], n, T(1))

proc numer*[T](x: Rational[T] | LazyRational[T]): T {.inline.} =
  ## 持っている分子を返す。`Rational` では既約、`LazyRational` では既約とは限らない。`O(1)`。
  x.num

proc denom*[T](x: Rational[T] | LazyRational[T]): T {.inline.} =
  ## 持っている分母を返す。いつも正。`Rational` では既約、`LazyRational` では既約とは限らない。`O(1)`。
  x.denLess1 + 1

proc reduce*[T](x: LazyRational[T]): LazyRational[T] =
  ## 同じ値を既約の分子・分母で表した `LazyRational` を返す。`O(log)`。
  let g = gcd(x.num, x.denom)
  competitionRaw(LazyRational[T], x.num div g, x.denom div g)

proc toRational*[T](x: LazyRational[T]): Rational[T] =
  ## 同じ値の既約分数 `Rational` を返す。`O(log)`。
  let r = x.reduce
  Rational[T](num: r.num, denLess1: r.denLess1)

proc toLazyRational*[T](x: Rational[T]): LazyRational[T] {.inline.} =
  ## 同じ値の `LazyRational` を返す。`O(1)`。
  LazyRational[T](num: x.num, denLess1: x.denLess1)

proc zero*[T](t: typedesc[Rational[T]]): Rational[T] {.inline.} =
  ## 加法の単位元 0/1。
  competitionRaw(Rational[T], T(0), T(1))

proc zero*[T](t: typedesc[LazyRational[T]]): LazyRational[T] {.inline.} =
  ## 加法の単位元 0/1。
  competitionRaw(LazyRational[T], T(0), T(1))

proc one*[T](t: typedesc[Rational[T]]): Rational[T] {.inline.} =
  ## 乗法の単位元 1/1。
  competitionRaw(Rational[T], T(1), T(1))

proc one*[T](t: typedesc[LazyRational[T]]): LazyRational[T] {.inline.} =
  ## 乗法の単位元 1/1。
  competitionRaw(LazyRational[T], T(1), T(1))

proc floor*[T](x: Rational[T] | LazyRational[T]): T {.inline.} =
  ## `x` 以下の最大の整数を返す。負の値でも正しい（`-1/2` なら `-1`）。`O(1)`。
  floorDiv(x.num, x.denom)

proc ceil*[T](x: Rational[T] | LazyRational[T]): T {.inline.} =
  ## `x` 以上の最小の整数を返す。負の値でも正しい（`-1/2` なら `0`）。`O(1)`。
  ceilDiv(x.num, x.denom)

proc `-`*[T](x: Rational[T]): Rational[T] {.inline.} =
  ## 加法の逆元。`O(1)`。
  Rational[T](num: -x.num, denLess1: x.denLess1)

proc `-`*[T](x: LazyRational[T]): LazyRational[T] {.inline.} =
  ## 加法の逆元。`O(1)`。
  LazyRational[T](num: -x.num, denLess1: x.denLess1)

proc abs*[T](x: Rational[T]): Rational[T] {.inline.} =
  ## 絶対値を返す。`O(1)`。
  if x.num < 0: -x else: x

proc abs*[T](x: LazyRational[T]): LazyRational[T] {.inline.} =
  ## 絶対値を返す。`O(1)`。
  if x.num < 0: -x else: x

proc recip*[T](x: Rational[T]): Rational[T] {.inline.} =
  ## 逆数 `1 / x` を返す。`x` が 0 なら `Defect`。`O(1)`。
  doAssert x.num != 0, "0 の逆数は存在しない"
  competitionWithSign(Rational[T], x.denom, x.num)

proc recip*[T](x: LazyRational[T]): LazyRational[T] {.inline.} =
  ## 逆数 `1 / x` を返す。`x` が 0 なら `Defect`。`O(1)`。
  doAssert x.num != 0, "0 の逆数は存在しない"
  competitionWithSign(LazyRational[T], x.denom, x.num)

proc `+`*[T](x, y: Rational[T]): Rational[T] =
  ## 和。結果が `T` に収まればよい。`O(log)` 時間。
  let (a, b, c, d) = (int64(x.num), int64(x.denom), int64(y.num), int64(y.denom))
  let g = gcd(b, d)
  if g == 1:
    return competitionNarrow(Rational[T], T, competitionDotDiv(a, d, c, b, 1), competitionDotDiv(b, d, 0, 0, 1))
  let g2 = gcd(competitionDotMod(a, d div g, c, b div g, g), g)
  competitionNarrow(Rational[T], T, competitionDotDiv(a, d div g, c, b div g, g2),
    competitionDotDiv(b div g, d div g2, 0, 0, 1))

proc `-`*[T](x, y: Rational[T]): Rational[T] {.inline.} =
  ## 差。結果が `T` に収まればよい。`O(log)` 時間。
  x + -y

proc `*`*[T](x, y: Rational[T]): Rational[T] =
  ## 積。結果が `T` に収まればよい。`O(log)` 時間。
  let g1 = gcd(x.num, y.denom)
  let g2 = gcd(y.num, x.denom)
  competitionNarrow(Rational[T], T,
    competitionDotDiv(int64(x.num div g1), int64(y.num div g2), 0, 0, 1),
    competitionDotDiv(int64(x.denom div g2), int64(y.denom div g1), 0, 0, 1))

proc `+`*[T](x, y: LazyRational[T]): LazyRational[T] {.inline.} =
  ## 和 `(a·d + c·b) / (b·d)`。`O(1)`。
  let (a, b, c, d) = (int64(x.num), int64(x.denom), int64(y.num), int64(y.denom))
  competitionNarrow(LazyRational[T], T, competitionDotDiv(a, d, c, b, 1), competitionDotDiv(b, d, 0, 0, 1))

proc `-`*[T](x, y: LazyRational[T]): LazyRational[T] {.inline.} =
  ## 差 `(a·d - c·b) / (b·d)`。`O(1)`。
  x + -y

proc `*`*[T](x, y: LazyRational[T]): LazyRational[T] {.inline.} =
  ## 積 `(a·c) / (b·d)`。`O(1)`。
  competitionNarrow(LazyRational[T], T, competitionDotDiv(int64(x.num), int64(y.num), 0, 0, 1),
    competitionDotDiv(int64(x.denom), int64(y.denom), 0, 0, 1))

proc `/`*[T](x, y: Rational[T]): Rational[T] {.inline.} =
  ## 商。`y` が 0 なら `Defect`。結果が `T` に収まればよい。`O(log)` 時間。
  x * y.recip

proc `/`*[T](x, y: LazyRational[T]): LazyRational[T] {.inline.} =
  ## 商 `(a·d) / (b·c)`。`y` が 0 なら `Defect`。`O(1)`。
  x * y.recip

proc `+`*[T](x: Rational[T]; n: T): Rational[T] {.inline.} =
  ## 整数との和。`O(1)`。
  competitionNarrow(Rational[T], T, competitionDotDiv(int64(x.num), 1, int64(n), int64(x.denom), 1), int64(x.denom))

proc `+`*[T](x: LazyRational[T]; n: T): LazyRational[T] {.inline.} =
  ## 整数との和 `(a + n·b) / b`。`O(1)`。
  competitionNarrow(LazyRational[T], T, competitionDotDiv(int64(x.num), 1, int64(n), int64(x.denom), 1), int64(x.denom))

proc `-`*[T](x: Rational[T]; n: T): Rational[T] {.inline.} =
  ## 整数との差。`O(1)`。
  -(-x + n)

proc `-`*[T](x: LazyRational[T]; n: T): LazyRational[T] {.inline.} =
  ## 整数との差 `(a - n·b) / b`。`O(1)`。
  -(-x + n)

proc `*`*[T](x: Rational[T]; n: T): Rational[T] {.inline.} =
  ## 整数との積。結果が `T` に収まればよい。`O(log)` 時間。
  x * toRational(n)

proc `*`*[T](x: LazyRational[T]; n: T): LazyRational[T] {.inline.} =
  ## 整数との積 `(a·n) / b`。`O(1)`。
  x * toLazyRational(n)

proc `/`*[T](x: Rational[T]; n: T): Rational[T] {.inline.} =
  ## 整数との商。`n` が 0 なら `Defect`。結果が `T` に収まればよい。`O(log)` 時間。
  x / toRational(n)

proc `/`*[T](x: LazyRational[T]; n: T): LazyRational[T] {.inline.} =
  ## 整数との商 `a / (b·n)`。`n` が 0 なら `Defect`。`O(1)`。
  x / toLazyRational(n)

proc `+=`*[T](x: var Rational[T]; y: Rational[T]) {.inline.} =
  ## `x = x + y`。
  x = x + y

proc `+=`*[T](x: var Rational[T]; n: T) {.inline.} =
  ## `x = x + n`。
  x = x + n

proc `+=`*[T](x: var LazyRational[T]; y: LazyRational[T]) {.inline.} =
  ## `x = x + y`。
  x = x + y

proc `+=`*[T](x: var LazyRational[T]; n: T) {.inline.} =
  ## `x = x + n`。
  x = x + n

proc `-=`*[T](x: var Rational[T]; y: Rational[T]) {.inline.} =
  ## `x = x - y`。
  x = x - y

proc `-=`*[T](x: var Rational[T]; n: T) {.inline.} =
  ## `x = x - n`。
  x = x - n

proc `-=`*[T](x: var LazyRational[T]; y: LazyRational[T]) {.inline.} =
  ## `x = x - y`。
  x = x - y

proc `-=`*[T](x: var LazyRational[T]; n: T) {.inline.} =
  ## `x = x - n`。
  x = x - n

proc `*=`*[T](x: var Rational[T]; y: Rational[T]) {.inline.} =
  ## `x = x * y`。
  x = x * y

proc `*=`*[T](x: var Rational[T]; n: T) {.inline.} =
  ## `x = x * n`。
  x = x * n

proc `*=`*[T](x: var LazyRational[T]; y: LazyRational[T]) {.inline.} =
  ## `x = x * y`。
  x = x * y

proc `*=`*[T](x: var LazyRational[T]; n: T) {.inline.} =
  ## `x = x * n`。
  x = x * n

proc `/=`*[T](x: var Rational[T]; y: Rational[T]) {.inline.} =
  ## `x = x / y`。`y` が 0 なら `Defect`。
  x = x / y

proc `/=`*[T](x: var Rational[T]; n: T) {.inline.} =
  ## `x = x / n`。`n` が 0 なら `Defect`。
  x = x / n

proc `/=`*[T](x: var LazyRational[T]; y: LazyRational[T]) {.inline.} =
  ## `x = x / y`。`y` が 0 なら `Defect`。
  x = x / y

proc `/=`*[T](x: var LazyRational[T]; n: T) {.inline.} =
  ## `x = x / n`。`n` が 0 なら `Defect`。
  x = x / n

proc cmp*[T](x, y: Rational[T]): int {.inline.} =
  ## `x` が小さければ負、等しければ 0、大きければ正。どの値でも桁あふれしない。`O(1)`。
  competitionCompareProducts(int64(x.num), int64(y.denom), int64(y.num), int64(x.denom))

proc cmp*[T](x, y: LazyRational[T]): int {.inline.} =
  ## `x` が小さければ負、等しければ 0、大きければ正。どの値でも桁あふれしない。`O(1)`。
  competitionCompareProducts(int64(x.num), int64(y.denom), int64(y.num), int64(x.denom))

proc `<`*[T](x, y: Rational[T]): bool {.inline.} =
  ## 値の大小で比べる。`O(1)`。
  cmp(x, y) < 0

proc `<`*[T](x, y: LazyRational[T]): bool {.inline.} =
  ## 値の大小で比べる。`O(1)`。
  cmp(x, y) < 0

proc `<=`*[T](x, y: Rational[T]): bool {.inline.} =
  ## 値の大小で比べる。`O(1)`。
  cmp(x, y) <= 0

proc `<=`*[T](x, y: LazyRational[T]): bool {.inline.} =
  ## 値の大小で比べる。`O(1)`。
  cmp(x, y) <= 0

proc `==`*[T](x, y: LazyRational[T]): bool {.inline.} =
  ## 約分した値が等しいか（`2/4 == 1/2`）。`O(1)`。
  cmp(x, y) == 0

proc hash*[T](x: LazyRational[T]): Hash {.error: "LazyRational はキーにできない。toRational した値を使う".}
  ## 同じ値でも表現が一つに決まらないので使えない。

proc `$`*[T](x: Rational[T] | LazyRational[T]): string =
  ## 保持している分子・分母の `"n/d"`。整数でも分母を付ける。
  $x.num & "/" & $x.denom
