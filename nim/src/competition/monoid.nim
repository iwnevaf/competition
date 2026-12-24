import competition/algebra
import competition/lambda

type
  Multiplicative*[T] = object
    ## 乗算 `*` を演算、`one(T)` を単位元とするモノイド。`Multiplicative[int]()` と書いて作る。
    ##
    ## 乗算が結合的で、`one(T)` が左右の単位元であることを前提とする。可換とはみなさない。

proc identity*[T](m: Multiplicative[T]): T {.inline.} =
  ## 乗法の単位元。
  mixin one
  one(T)

proc op*[T](m: Multiplicative[T]; a, b: T): T {.inline.} =
  ## `a * b`。
  mixin `*`
  a * b

template Value*(M: typedesc): typedesc =
  ## モノイド `M` の値の型。`identity(m)` の返り値の型を指す。
  mixin identity
  typeof(identity(competitionArgOf(M)))

type
  Monoid* = concept m
    ## 値の型と結合的な二項演算、その単位元の組。
    ##
    ## `identity(m)` と `op(m, a, b)` を最上位で定義した型は、宣言しなくてもすべてモノイドになる。
    ## 行列の一辺のように実行時の文脈が必要なら、`m` のフィールドに持たせる。
    ## `m` の文脈で有効な値 `a`・`b`・`c` について、次を満たさなければならない。可換性は仮定しない。
    ##
    ## - 結合則: `op(m, op(m, a, b), c) == op(m, a, op(m, b, c))`
    ## - 左右単位元: `op(m, identity(m), a) == a == op(m, a, identity(m))`
    op(m, identity(m), identity(m)) is typeof(identity(m))
  Group* = concept m
    ## 各値が逆元 `inv(m, a)` を持つモノイド。`op(m, a, inv(m, a)) == identity(m) == op(m, inv(m, a), a)`。
    m is Monoid
    inv(m, identity(m)) is typeof(identity(m))
