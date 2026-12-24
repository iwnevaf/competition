import std/algorithm
import std/options

type
  BitSieve* = object
    ## 奇数だけをビットで持つ篩。上限 `limit` の 2 乗までの判定と分解ができる。
    ## メモリは約 `limit / 16` バイトと素数の列。以下の `π(x)` は `x` 以下の素数の個数。
    bound: int
    composite: seq[uint64]
    list: seq[int]
  SpfSieve* = object
    ## 奇数の最小素因数表を持つ篩。手続きと結果は `BitSieve` と同じで、`limit` 以下の分解が速い。
    ## メモリは約 `limit` バイトと素数の列。
    bound: int
    table: seq[uint16]
    list: seq[int]

proc competitionDivisorsOf*[T](factors: seq[(T, int)]): seq[T] =
  ## 素因数分解の結果から、正の約数を昇順に作る。
  result = @[T(1)]
  for (p, e) in factors:
    var start = 0
    for _ in 0 ..< e:
      let stop = result.len
      for i in start ..< stop: result.add result[i] * p
      start = stop
  result.sort

proc competitionCheckRange(limit, n: int) {.inline.} =
  doAssert n >= 0 and (limit >= 3037000500 or n <= limit * limit), "n が 0 以上 limit の 2 乗以下でない"

proc competitionDivMod(n, p: int): (int, int) {.inline.} =
  if (n or p) shr 32 == 0:
    let (a, b) = (cast[uint32](n), cast[uint32](p))
    (int(a div b), int(a mod b))
  else:
    let (a, b) = (cast[uint64](n), cast[uint64](p))
    (int(a div b), int(a mod b))

proc competitionTrialFactor(primes: seq[int]; n: int): int =
  for p in primes:
    let (q, r) = competitionDivMod(n, p)
    if p > q: break
    if r == 0: return p
  n

proc competitionDivideOut(factors: var seq[(int, int)]; n, p: int): int {.inline.} =
  result = n
  var e = 1
  while true:
    let (q, r) = competitionDivMod(result, p)
    if r != 0: break
    result = q
    inc e
  factors.add (p, e)

proc competitionIsOddPrime(s: BitSieve; i: int): bool {.inline.} =
  (s.composite[i shr 6] shr (i and 63) and 1) == 0

proc initBitSieve*(limit: int): BitSieve =
  ## `limit` 以下を篩う。`limit` が負なら `Defect`。`O(limit log log limit)` 時間。
  doAssert limit >= 0, "limit は 0 以上にする"
  result.bound = limit
  let odds = limit div 2 + limit mod 2
  result.composite = newSeq[uint64](odds div 64 + ord(odds mod 64 > 0))
  var p = 3
  while p <= limit div p:
    if result.competitionIsOddPrime(p div 2):
      var i = p * p div 2
      while i < odds:
        result.composite[i shr 6] = result.composite[i shr 6] or 1'u64 shl (i and 63)
        i += p
    p += 2
  var count = ord(limit >= 2)
  for i in 1 ..< odds: count += ord(result.competitionIsOddPrime(i))
  result.list = newSeqOfCap[int](count)
  if limit >= 2: result.list.add 2
  for i in 1 ..< odds:
    if result.competitionIsOddPrime(i): result.list.add 2 * i + 1

proc initSpfSieve*(limit: int): SpfSieve =
  ## `limit` 以下を篩う。`limit` が負か `2^32` 以上なら `Defect`。`O(limit log log limit)` 時間。
  doAssert limit in 0 .. int(high(uint32)), "SpfSieve の limit は 0 以上 2^32 未満にする"
  result.bound = limit
  let odds = limit div 2 + limit mod 2
  result.table = newSeq[uint16](odds)
  var p = 3
  while p <= limit div p:
    if result.table[p div 2] == 0:
      var i = p * p div 2
      while i < odds:
        if result.table[i] == 0: result.table[i] = uint16(p)
        i += p
    p += 2
  var count = ord(limit >= 2)
  for i in 1 ..< odds: count += ord(result.table[i] == 0)
  result.list = newSeqOfCap[int](count)
  if limit >= 2: result.list.add 2
  for i in 1 ..< odds:
    if result.table[i] == 0: result.list.add 2 * i + 1

proc limit*(s: BitSieve | SpfSieve): int {.inline.} =
  ## 作成時の上限。
  s.bound

proc primes*(s: BitSieve | SpfSieve): lent seq[int] {.inline.} =
  ## `limit` 以下の素数の昇順の列。
  s.list

proc primesUpTo*(limit: int): seq[int] =
  ## `limit` 以下の素数を昇順で返す。`limit` が負なら `Defect`。`O(limit log log limit)` 時間。
  initBitSieve(limit).list

proc competitionSmallPrime(s: BitSieve; n: int): bool {.inline.} =
  if n mod 2 == 0: n == 2
  else: n > 1 and s.competitionIsOddPrime(n div 2)

proc competitionSmallFactor(s: SpfSieve; n: int): int {.inline.} =
  if n mod 2 == 0: return 2
  let p = int(s.table[n div 2])
  if p == 0: n else: p

proc competitionFactor(s: BitSieve; n: int): int =
  if n <= s.bound and s.competitionSmallPrime(n): n else: competitionTrialFactor(s.list, n)

proc competitionFactor(s: SpfSieve; n: int): int =
  if n <= s.bound: s.competitionSmallFactor(n) else: competitionTrialFactor(s.list, n)

proc isPrime*(s: BitSieve; n: int): bool =
  ## `n` が素数か。`n <= limit` は `O(1)`、それより大きい値は `O(π(√n))`。
  ## `n` が負か `limit` の 2 乗を超えるなら `Defect`。
  competitionCheckRange(s.bound, n)
  if n <= s.bound: s.competitionSmallPrime(n) else: n > 1 and competitionTrialFactor(s.list, n) == n

proc isPrime*(s: SpfSieve; n: int): bool =
  ## `n` が素数か。`n <= limit` は `O(1)`、それより大きい値は `O(π(√n))`。
  ## `n` が負か `limit` の 2 乗を超えるなら `Defect`。
  competitionCheckRange(s.bound, n)
  n > 1 and s.competitionFactor(n) == n

proc smallestPrimeFactor*(s: BitSieve | SpfSieve; n: int): Option[int] =
  ## 最小の素因数。0 と 1 は `none`。`O(π(√n))` 時間で、`SpfSieve` の `n <= limit` は `O(1)`。
  ## `n` が負か `limit` の 2 乗を超えるなら `Defect`。
  competitionCheckRange(s.bound, n)
  if n > 1: result = some(s.competitionFactor(n))

proc factorize*(s: BitSieve; n: int): seq[(int, int)] =
  ## `(素数, 指数)` を素数の昇順で返す。1 は空。`O(π(√n) + log n)` 時間。
  ## `n` が 0 以下か `limit` の 2 乗を超えるなら `Defect`。
  competitionCheckRange(s.bound, n)
  doAssert n > 0, "0 は素因数分解できない"
  var n = n
  if not (n <= s.bound and s.competitionSmallPrime(n)):
    for p in s.list:
      let (q, r) = competitionDivMod(n, p)
      if p > q: break
      if r == 0:
        n = result.competitionDivideOut(q, p)
        if n <= s.bound and s.competitionSmallPrime(n): break
  if n > 1: result.add (n, 1)

proc factorize*(s: SpfSieve; n: int): seq[(int, int)] =
  ## `(素数, 指数)` を素数の昇順で返す。1 は空。
  ## `n <= limit` は `O(log n)`、それより大きい値は `O(π(√n) + log n)` 時間。
  ## `n` が 0 以下か `limit` の 2 乗を超えるなら `Defect`。
  competitionCheckRange(s.bound, n)
  doAssert n > 0, "0 は素因数分解できない"
  var n = n
  if n > s.bound:
    for p in s.list:
      let (q, r) = competitionDivMod(n, p)
      if p > q: break
      if r == 0:
        n = result.competitionDivideOut(q, p)
        if n <= s.bound: break
  if n <= s.bound:
    while n > 1:
      let p = s.competitionSmallFactor(n)
      n = result.competitionDivideOut(competitionDivMod(n, p)[0], p)
  else: result.add (n, 1)

proc divisors*(s: BitSieve | SpfSieve; n: int): seq[int] =
  ## 正の約数を昇順で返す。`factorize` の時間と `O(τ log τ)`（`τ` は約数の個数）。
  ## `n` が 0 以下か `limit` の 2 乗を超えるなら `Defect`。
  competitionDivisorsOf(s.factorize(n))
