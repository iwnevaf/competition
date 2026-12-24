type
  Additive*[T] = object
    ## 和のモノイド。演算は `a + b`、単位元は `zero(T)`、逆元は `-a`。`Additive[int]()` と書いて作る。
    ##
    ## 組み込みの整数型・`Fp`・有理数で使える。符号なし整数には逆元がない。浮動小数点数は対象外。
    ## あふれたときの挙動は `T` の加算に従う。
    ##
    ## ```nim
    ## let a = [3, 1, 4].segmentTree(Additive[int]())
    ## doAssert a.fold(0 ..< 2) == 4
    ## ```
  Min*[T] = object
    ## 最小値のモノイド。演算は小さい方、単位元は `high(T)`。`Min[int]()` と書いて作る。
    ##
    ## 大小が等しくても区別できる値では、左の値を返す。
  Max*[T] = object
    ## 最大値のモノイド。演算は大きい方、単位元は `low(T)`。`Max[int]()` と書いて作る。
    ##
    ## 大小が等しくても区別できる値では、右の値を返す。

template zero*[T: SomeNumber](t: typedesc[T]): T =
  ## 加法の単位元 `0` を返す。`zero(int)` と書く。独自の型では `zero(T)` を多重定義する。
  T(0)

template one*[T: SomeNumber](t: typedesc[T]): T =
  ## 乗法の単位元 `1` を返す。`one(int)` と書く。独自の型では `one(T)` を多重定義する。
  T(1)

proc identity*[T](m: Additive[T]): T {.inline.} =
  ## 和の単位元 `zero(T)` を返す。
  mixin zero
  zero(T)

proc op*[T](m: Additive[T]; a, b: T): T {.inline.} =
  ## 和 `a + b` を返す。
  mixin `+`
  a + b

proc inv*[T: not SomeUnsignedInt](m: Additive[T]; a: T): T {.inline.} =
  ## `a` の逆元 `-a` を返す。符号なし整数では使えない。符号付き整数の最小値は渡さない。
  mixin `-`
  -a

proc identity*[T](m: Min[T]): T {.inline.} =
  ## 最小値の単位元 `high(T)` を返す。独自の型では `high(T)` を多重定義する。
  mixin high
  high(T)

proc op*[T](m: Min[T]; a, b: T): T {.inline.} =
  ## 小さい方を返す。等しければ `a`。
  mixin `<`
  if b < a: b else: a

proc identity*[T](m: Max[T]): T {.inline.} =
  ## 最大値の単位元 `low(T)` を返す。独自の型では `low(T)` を多重定義する。
  mixin low
  low(T)

proc op*[T](m: Max[T]; a, b: T): T {.inline.} =
  ## 大きい方を返す。等しければ `b`。
  mixin `<`
  if b < a: a else: b

template isCommutative*(M: typedesc): bool =
  ## モノイド `M` の演算が可換かを返す目印。既定は `false`。`FenwickTree` に渡す演算に必要。
  ##
  ## 自作の演算 `MyMonoid` が可換なら、`template isCommutative(M: typedesc[MyMonoid]): bool = true` を最上位で定義する。
  ## すべての値で `op(m, a, b) == op(m, b, a)` でなければならない。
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
