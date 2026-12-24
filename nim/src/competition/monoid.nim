import competition/algebra
import competition/lambda

type
  Multiplicative*[T] = object
    ## 積のモノイド。演算は `a * b`、単位元は `one(T)`。`Multiplicative[int]()` と書いて作る。
    ##
    ## `T` の乗算は結合的であるとする。あふれたときの挙動は `T` の乗算に従う。可換とはみなさないので、`FenwickTree` には渡せない。
    ##
    ## ```nim
    ## let a = [2, 3, 5].segmentTree(Multiplicative[int]())
    ## doAssert a.fold(1 ..< 3) == 15
    ## ```

proc identity*[T](m: Multiplicative[T]): T {.inline.} =
  ## 積の単位元 `one(T)` を返す。
  mixin one
  one(T)

proc op*[T](m: Multiplicative[T]; a, b: T): T {.inline.} =
  ## 積 `a * b` を返す。
  mixin `*`
  a * b

template Value*(M: typedesc): typedesc =
  ## モノイド `M` の値の型を返す。`identity(m)` の返り値の型を指す。
  mixin identity
  typeof(identity(competitionArgOf(M)))

type
  Monoid* = concept m
    ## データ構造や `binaryPow` に渡す演算。値の型・結合的な二項演算・単位元の組を表す。
    ##
    ## 自作の演算は、新しい型に `identity(m)` と `op(m, a, b)` を定義して表す（最上位に置く。宣言は要らない）。
    ## 行列の一辺のように実行時に決まる値は、フィールドに持たせる。
    ## 値 `a`・`b`・`c` について、次を満たすように定義する。可換でなくてよい。
    ##
    ## - 結合則: `op(m, op(m, a, b), c) == op(m, a, op(m, b, c))`
    ## - 単位元: `op(m, identity(m), a) == a == op(m, a, identity(m))`
    ##
    ## 和・最小値・最大値・積には、用意済みの `Additive`・`Min`・`Max`・`Multiplicative` を使う。
    ##
    ## ```nim
    ## type Concat = object # 文字列の連結
    ## proc identity(m: Concat): string = ""
    ## proc op(m: Concat; a, b: string): string = a & b
    ##
    ## doAssert ["x", "y", "z"].segmentTree(Concat()).fold(1 .. ^1) == "yz"
    ## ```
    op(m, identity(m), identity(m)) is typeof(identity(m))
  Group* = concept m
    ## 逆元を持つモノイド。`Monoid` の 2 つに加えて、逆元を返す `inv(m, a)` を定義した型が当てはまる。
    ##
    ## すべての値 `a` で `op(m, a, inv(m, a)) == identity(m) == op(m, inv(m, a), a)` を満たすように定義する。
    m is Monoid
    inv(m, identity(m)) is typeof(identity(m))
