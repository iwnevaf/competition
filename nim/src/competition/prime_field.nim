import competition/binary_power
import std/options

proc competitionIsFieldModulus(p: int): bool =
  if p < 2 or p >= 1 shl 31: return false
  if p mod 2 == 0: return p == 2
  var d = 3
  while d <= p div d:
    if p mod d == 0: return false
    d += 2
  true

template competitionFieldValue(p: static int): typedesc =
  when competitionIsFieldModulus(p): uint32
  else: {.error: "Fp の法は 2^31 未満の素数にする: " & $p.}

type Fp*[P: static int] = object
  ## 素数 `P` を法とする有限体の要素。`P` は `2^31` 未満の素数で、満たさなければコンパイルエラー。
  ## `type Mint = Fp[998244353]` のように別名を付けて使う。`var` で宣言しただけの値は 0。
  ## `int` とも `+ - * /` と複合代入で演算できる。大小は代表元で比べる。
  v: competitionFieldValue(P)

proc init*[P: static int](t: typedesc[Fp[P]]; x: SomeInteger): Fp[P] {.inline.} =
  ## 整数 `x` を `P` で割った余り（負の値も `0 ..< P` へ）に写す。`O(1)`。
  when x is SomeUnsignedInt: Fp[P](v: uint32(uint64(x) mod uint64(P)))
  else:
    let r = int64(x) mod int64(P)
    Fp[P](v: uint32(if r < 0: r + int64(P) else: r))

proc modulus*[P: static int](t: typedesc[Fp[P]]): int {.inline.} =
  ## 法 `P`。
  P

proc zero*[P: static int](t: typedesc[Fp[P]]): Fp[P] {.inline.} =
  ## 加法の単位元 0。
  Fp[P](v: 0)

proc one*[P: static int](t: typedesc[Fp[P]]): Fp[P] {.inline.} =
  ## 乗法の単位元 1。
  Fp[P](v: 1)

proc value*[P: static int](x: Fp[P]): int {.inline.} =
  ## 代表元（`0 ..< P`）。
  int(x.v)

proc `$`*[P: static int](x: Fp[P]): string =
  ## 代表元の 10 進表記。
  $x.v

proc `<`*[P: static int](x, y: Fp[P]): bool {.inline.} =
  ## 代表元の大小で比べる。
  x.v < y.v

proc `<=`*[P: static int](x, y: Fp[P]): bool {.inline.} =
  ## 代表元の大小で比べる。
  x.v <= y.v

proc `+`*[P: static int](x, y: Fp[P]): Fp[P] {.inline.} =
  ## 和。`O(1)`。
  let s = x.v + y.v
  Fp[P](v: if s >= uint32(P): s - uint32(P) else: s)

proc `-`*[P: static int](x, y: Fp[P]): Fp[P] {.inline.} =
  ## 差。`O(1)`。
  Fp[P](v: if x.v >= y.v: x.v - y.v else: x.v + uint32(P) - y.v)

proc `-`*[P: static int](x: Fp[P]): Fp[P] {.inline.} =
  ## 加法の逆元。`O(1)`。
  Fp[P](v: if x.v == 0: 0'u32 else: uint32(P) - x.v)

proc `*`*[P: static int](x, y: Fp[P]): Fp[P] {.inline.} =
  ## 積。`O(1)`。
  Fp[P](v: uint32(uint64(x.v) * uint64(y.v) mod uint64(P)))

proc inv*[P: static int](x: Fp[P]): Fp[P] =
  ## 乗法の逆元。`x` が 0 なら `Defect`。拡張ユークリッドの互除法で `O(log P)`。
  doAssert x.v != 0, "0 の逆元は存在しない"
  var (a, b) = (int64(x.v), int64(P))
  var (u, v) = (1'i64, 0'i64)
  while b != 0:
    let q = a div b
    (a, b) = (b, a - q * b)
    (u, v) = (v, u - q * v)
  Fp[P].init(u)

proc checkedInv*[P: static int](x: Fp[P]): Option[Fp[P]] =
  ## 乗法の逆元。`x` が 0 なら `none`。`O(log P)`。
  if x.v != 0: result = some(x.inv)

proc invFermat*[P: static int](x: Fp[P]): Fp[P] =
  ## `x^(P-2)` で求める乗法の逆元。値は `inv` と同じ。`x` が 0 なら `Defect`。`O(log P)`。
  doAssert x.v != 0, "0 の逆元は存在しない"
  binaryPowMul(x, P - 2)

proc `/`*[P: static int](x, y: Fp[P]): Fp[P] {.inline.} =
  ## 商。`y` が 0 なら `Defect`。`O(log P)`。
  x * y.inv

proc `+`*[P: static int](x: Fp[P]; y: int): Fp[P] {.inline.} =
  ## 整数を `init` で写してから足す。
  x + Fp[P].init(y)

proc `+`*[P: static int](x: int; y: Fp[P]): Fp[P] {.inline.} =
  ## 整数を `init` で写してから足す。
  Fp[P].init(x) + y

proc `-`*[P: static int](x: Fp[P]; y: int): Fp[P] {.inline.} =
  ## 整数を `init` で写してから引く。
  x - Fp[P].init(y)

proc `-`*[P: static int](x: int; y: Fp[P]): Fp[P] {.inline.} =
  ## 整数を `init` で写してから引く。
  Fp[P].init(x) - y

proc `*`*[P: static int](x: Fp[P]; y: int): Fp[P] {.inline.} =
  ## 整数を `init` で写してから掛ける。
  x * Fp[P].init(y)

proc `*`*[P: static int](x: int; y: Fp[P]): Fp[P] {.inline.} =
  ## 整数を `init` で写してから掛ける。
  Fp[P].init(x) * y

proc `/`*[P: static int](x: Fp[P]; y: int): Fp[P] {.inline.} =
  ## 整数を `init` で写してから割る。`y` が `P` の倍数なら `Defect`。
  x / Fp[P].init(y)

proc `/`*[P: static int](x: int; y: Fp[P]): Fp[P] {.inline.} =
  ## 整数を `init` で写してから割る。`y` が 0 なら `Defect`。
  Fp[P].init(x) / y

proc `+=`*[P: static int](x: var Fp[P]; y: Fp[P]) {.inline.} =
  ## `x = x + y`。
  x = x + y

proc `+=`*[P: static int](x: var Fp[P]; y: int) {.inline.} =
  ## `x = x + y`。
  x = x + y

proc `-=`*[P: static int](x: var Fp[P]; y: Fp[P]) {.inline.} =
  ## `x = x - y`。
  x = x - y

proc `-=`*[P: static int](x: var Fp[P]; y: int) {.inline.} =
  ## `x = x - y`。
  x = x - y

proc `*=`*[P: static int](x: var Fp[P]; y: Fp[P]) {.inline.} =
  ## `x = x * y`。
  x = x * y

proc `*=`*[P: static int](x: var Fp[P]; y: int) {.inline.} =
  ## `x = x * y`。
  x = x * y

proc `/=`*[P: static int](x: var Fp[P]; y: Fp[P]) {.inline.} =
  ## `x = x / y`。`y` が 0 なら `Defect`。
  x = x / y

proc `/=`*[P: static int](x: var Fp[P]; y: int) {.inline.} =
  ## `x = x / y`。`y` が `P` の倍数なら `Defect`。
  x = x / y

proc parse*[P: static int](t: typedesc[Fp[P]]; s: string): Fp[P] =
  ## 符号を省略できる 10 進数を `P` で割った余りにする。桁数に上限はない。
  ## 空文字列・符号だけ・数字以外を含む場合は `ValueError`。`O(桁数)`。
  let start = ord(s.len > 0 and s[0] in {'+', '-'})
  if s.len == start: raise newException(ValueError, "Fp に変換できない: " & s)
  var r = 0'u64
  for i in start ..< s.len:
    if s[i] notin {'0' .. '9'}: raise newException(ValueError, "Fp に変換できない: " & s)
    r = (r * 10 + uint64(ord(s[i]) - ord('0'))) mod uint64(P)
  result = Fp[P](v: uint32(r))
  if s[0] == '-': result = -result
