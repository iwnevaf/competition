import competition/monoid

type
  BinaryPower*[M] = object
    ## 底を固定して、いろいろな指数のべき乗を求める表。計算した二乗を保持して使い回す。
    ##
    ## 作るには `initBinaryPower`（任意のモノイド）か `initBinaryPowerMul`（乗算）、求めるには `pow` を使う。
    ## 1 回だけ求めるなら `binaryPow`・`binaryPowMul` を使う。
    ##
    ## ```nim
    ## var powers = initBinaryPowerMul(3)
    ## doAssert powers.pow(4) == 81
    ## ```
    squares: seq[Value(M)]
    monoid: M

proc initBinaryPower*[V; M: Monoid](base: sink V; m: M): BinaryPower[M] =
  ## 底を `base`、演算を `m` とする表を作る。演算はまだ行わない。
  ##
  ## 使っている間に、`m` の演算の文脈（法など）を変えてはならない。変わる場合は作り直す。
  var first: Value(M) = base
  BinaryPower[M](squares: @[move(first)], monoid: m)

proc initBinaryPowerMul*[T](base: sink T): BinaryPower[Multiplicative[T]] =
  ## 底を `base`、演算を乗算 `*` とする表を作る。`initBinaryPower(base, Multiplicative[T]())` と同じ。
  initBinaryPower(base, Multiplicative[T]())

proc pow*[M](p: var BinaryPower[M]; e: int): Value(M) =
  ## 底の `e` 乗、つまり底を `e` 個並べて演算した値を返す。0 乗は単位元を返す。負の `e` は `Defect`。
  ##
  ## 演算は `e` の二進数での桁数 `L` に対して `O(L)` 回で、計算済みの二乗は使い回す。可換でなくてよい。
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
  ## `base` の `e` 乗、つまり `base` を `e` 個並べて `m` で演算した値を返す。0 乗は単位元を返す。負の `e` は `Defect`。
  ##
  ## 演算は `O(log e)` 回で、可換でなくてよい。演算が普通の乗算なら `binaryPowMul`、同じ底で何度も求めるなら `BinaryPower` を使う。
  ##
  ## ```nim
  ## doAssert binaryPow(3, 4, Additive[int]()) == 12 # 3 + 3 + 3 + 3
  ## ```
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
  ## `base` の `e` 乗を、乗算 `*` で求めて返す。0 乗は 1 を返す。負の `e` は `Defect`。
  ##
  ## 乗算は `O(log e)` 回。余りを求めるなら `Fp` を使う。
  ##
  ## ```nim
  ## doAssert binaryPowMul(3, 4) == 81
  ## ```
  binaryPow(base, e, Multiplicative[T]())
