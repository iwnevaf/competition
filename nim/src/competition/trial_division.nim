import competition/prime_sieve

proc competitionToUint64[T: SomeInteger](n: T): uint64 {.inline.} =
  when T is SomeSignedInt: doAssert n >= 0, "n は 0 以上にする"
  uint64(n)

proc isPrime*[T: SomeInteger](n: T): bool =
  ## `n` が素数か。0 と 1 は `false`。`n` が負なら `Defect`。`O(√n)` 時間。
  let n = competitionToUint64(n)
  if n < 2 or n mod 2 == 0: return n == 2
  var p = 3'u64
  while p <= n div p:
    if n mod p == 0: return false
    p += 2
  true

proc factorize*[T: SomeInteger](n: T): seq[(T, int)] =
  ## `(素数, 指数)` を素数の昇順で返す。1 は空。`n` が 0 以下なら `Defect`。`O(√n)` 時間。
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
  ## 正の約数を昇順で返す。`n` が 0 以下なら `Defect`。`O(√n + τ log τ)` 時間（`τ` は約数の個数）。
  competitionDivisorsOf(factorize(n))
