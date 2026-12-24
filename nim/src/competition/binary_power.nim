import competition/monoid

type
  BinaryPower*[M] = object
    ## 固定した底のべき乗をモノイドの演算で求める。二乗した値は必要な分だけ保持して再利用する。
    squares: seq[Value(M)]
    monoid: M

proc initBinaryPower*[V; M: Monoid](base: sink V; m: M): BinaryPower[M] =
  ## 底 `base` とモノイド `m` を保持する。構築時に演算は行わない。
  ##
  ## 二乗した値を再利用するため、使っている間は単位元と演算の結果を決める文脈（法など）を変えてはならない。
  var first: Value(M) = base
  BinaryPower[M](squares: @[move(first)], monoid: m)

proc initBinaryPowerMul*[T](base: sink T): BinaryPower[Multiplicative[T]] =
  ## 乗算 `*` と単位元 `one(T)` で `initBinaryPower(base, Multiplicative[T]())` を作る。
  initBinaryPower(base, Multiplicative[T]())

proc pow*[M](p: var BinaryPower[M]; e: int): Value(M) =
  ## 底の `e` 乗を返す。`e` が 0 なら演算せず単位元を返す。負なら `Defect`。
  ##
  ## `e` のビット長を `L` とすると、未計算の二乗を最大 `L - 1` 回行い、さらに立っているビットごとに 1 回演算する。
  ## 演算は左から順に適用するため、可換でなくてよい。
  mixin identity, op
  doAssert e >= 0, "指数は 0 以上"
  result = identity(p.monoid)
  var (rest, i) = (e, 0)
  while rest > 0:
    if i == p.squares.len: p.squares.add op(p.monoid, p.squares[i - 1], p.squares[i - 1])
    if (rest and 1) == 1: result = op(p.monoid, result, p.squares[i])
    rest = rest shr 1
    inc i

proc binaryPow*[V; M: Monoid](base: sink V; e: int; m: M): Value(M) =
  ## モノイド `m` の演算で `base` の `e` 乗を返す。`e` が 0 なら単位元を返す。負なら `Defect`。
  ##
  ## 正の `e` のビット長を `L` とすると、二乗を `L - 1` 回と、立っているビットごとに 1 回の演算を行う。
  ## 演算は左から順に適用するため、可換でなくてよい。
  mixin identity, op
  doAssert e >= 0, "指数は 0 以上"
  result = identity(m)
  if e == 0: return
  var square: Value(M) = base
  var rest = e
  while true:
    if (rest and 1) == 1: result = op(m, result, square)
    rest = rest shr 1
    if rest == 0: break
    square = op(m, square, square)

proc binaryPowMul*[T](base: sink T; e: int): T =
  ## 乗算 `*` と単位元 `one(T)` で `base` の `e` 乗を返す。`binaryPow(base, e, Multiplicative[T]())` と同じ。
  binaryPow(base, e, Multiplicative[T]())
