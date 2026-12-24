import competition/prime_sieve

proc competitionToUint64[T: SomeInteger](n: T): uint64 {.inline.} =
  when T is SomeSignedInt: doAssert n >= 0, "n は 0 以上にする"
  uint64(n)

proc isPrime*[T: SomeInteger](n: T): bool =
  ## `n` が素数なら `true` を返す。0 と 1 は `false`。`n` が負なら `Defect`。前処理はいらない。`O(√n)`。
  let n = competitionToUint64(n)
  if n < 2 or n mod 2 == 0: return n == 2
  var p = 3'u64
  while p <= n div p:
    if n mod p == 0: return false
    p += 2
  true

proc factorize*[T: SomeInteger](n: T): seq[(T, int)] =
  ## `n` の素因数分解を、`(素数, 指数)` を素数の昇順に並べた列で返す。`n = 1` なら空。`O(√n)`。
  ##
  ## `360 = 2^3 · 3^2 · 5` なら `@[(2, 3), (3, 2), (5, 1)]`。`n` が 0 以下なら `Defect`。
  ## 前処理はいらない。多数の値を分解するなら `SpfSieve` を使う。
  var n = competitionToUint64(n)
  doAssert n > 0, "0 は素因数分解できない"
  var p = 2'u64
  while p <= n div p:
    var e = 0
    while n mod p == 0:
      n = n div p
      inc e
    if e > 0: result.add (T(p), e)
    p += (if p == 2: 1 else: 2)
  if n > 1: result.add (T(n), 1)

proc divisors*[T: SomeInteger](n: T): seq[T] =
  ## `n` の正の約数を、昇順に重複なく並べた列で返す。`O(√n + τ log τ)`（`τ` は約数の個数）。
  ##
  ## `12.divisors` は `@[1, 2, 3, 4, 6, 12]`。`n` が 0 以下なら `Defect`。前処理はいらない。
  competitionDivisorsOf(factorize(n))
