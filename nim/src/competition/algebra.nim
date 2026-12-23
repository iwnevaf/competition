type
  Additive*[T] = object
    ## 加算 `+` を演算、`zero(T)` を単位元とするモノイド。`Additive[int]()` と書いて作る。
    ##
    ## 単項の `-` を持つ `T` では、逆元を `-a` とする群にもなる。符号付き整数の最小値の逆元は契約の範囲外とする。
    ## 浮動小数点数は対象外。
  Min*[T] = object
    ## 最小値を取る演算と、単位元 `high(T)` のモノイド。同値で区別できる値を比べたときは左の引数を返す。
  Max*[T] = object
    ## 最大値を取る演算と、単位元 `low(T)` のモノイド。同値で区別できる値を比べたときは右の引数を返す。

template zero*[T: SomeNumber](t: typedesc[T]): T =
  ## 加法の単位元。独自の型では `zero(T)` を多重定義する。
  T(0)

template one*[T: SomeNumber](t: typedesc[T]): T =
  ## 乗法の単位元。独自の型では `one(T)` を多重定義する。
  T(1)

proc identity*[T](m: Additive[T]): T {.inline.} =
  ## 加法の単位元。
  mixin zero
  zero(T)

proc op*[T](m: Additive[T]; a, b: T): T {.inline.} =
  ## `a + b`。
  mixin `+`
  a + b

proc inv*[T: not SomeUnsignedInt](m: Additive[T]; a: T): T {.inline.} =
  ## `-a`。符号なし整数では使えない。
  mixin `-`
  -a

proc identity*[T](m: Min[T]): T {.inline.} =
  ## `T` の最大値。独自の型では `high(T)` を多重定義する。
  mixin high
  high(T)

proc op*[T](m: Min[T]; a, b: T): T {.inline.} =
  ## 小さい方。同値なら `a`。
  mixin `<`
  if b < a: b else: a

proc identity*[T](m: Max[T]): T {.inline.} =
  ## `T` の最小値。独自の型では `low(T)` を多重定義する。
  mixin low
  low(T)

proc op*[T](m: Max[T]; a, b: T): T {.inline.} =
  ## 大きい方。同値なら `b`。
  mixin `<`
  if b < a: a else: b

template isCommutative*(M: typedesc): bool =
  ## モノイド `M` の演算が可換であることを表す目印。既定は `false`。
  ##
  ## 独自のモノイドが可換なら `template isCommutative(M: typedesc[MyMonoid]): bool = true` を最上位で定義する。
  ## すべての有効な値で `op(m, a, b) == op(m, b, a)` でなければならない。
  false

template isCommutative*[T](M: typedesc[Additive[T]]): bool =
  ## 加算は可換とみなす。
  true

template isCommutative*[T](M: typedesc[Min[T]]): bool =
  ## 最小値は可換。
  true

template isCommutative*[T](M: typedesc[Max[T]]): bool =
  ## 最大値は可換。
  true
