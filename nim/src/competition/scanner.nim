import std/parseutils
import std/typetraits
import competition/lambda

type Scanner* = ref object
  ## 入力を空白と改行で区切り、先頭から 1 つずつ、指定した型で読む。
  ##
  ## 連続した空白や空行は 1 つの区切りとみなすので、行を意識しなくてよい。値は、手続きを呼んだ順に読まれる。
  ##
  ## - 作る: `initScanner(stdin.readAll)`・`interactiveScanner()`（インタラクティブ問題）
  ## - 整数: `nextInt`。`n` 個なら `ints(n)`。1 始まりの番号は `nextInt1`（1 を引いて返す）
  ## - 文字列: `nextString`・`chars`・`nextChar`。浮動小数: `nextFloat`
  ## - ほかの型: `sc.read(T)`。くり返し: `sc.readSeq(n, f)`
  ##
  ## トークンが足りないときと、型に合わないときは `Defect`。
  ##
  ## ```nim
  ## let sc = initScanner("3 2\n1 -2 3\nabc\n")
  ## let (n, k) = (sc.nextInt, sc.nextInt1)
  ## doAssert (n, k) == (3, 1)
  ## doAssert sc.ints(n) == @[1, -2, 3]
  ## doAssert sc.nextString == "abc"
  ## ```
  buf: string
  pos: int
  file: File

proc initScanner*(input: sink string): Scanner =
  ## 入力の全体 `input` を先頭から読む `Scanner` を返す。提出コードでは `initScanner(stdin.readAll)` と書く。
  Scanner(buf: input)

proc initScanner*(file: File): Scanner =
  ## `file` から、トークンが必要になったときだけ 1 行ずつ読む `Scanner` を返す。
  Scanner(file: file)

proc interactiveScanner*(): Scanner =
  ## 標準入力から、トークンが必要になったときだけ 1 行ずつ読む `Scanner` を返す。インタラクティブ問題で使う。
  ##
  ## 出力には、行ごとに送り出す `echo` を使う（`stdout.writeLine` は送り出さない）。
  initScanner(stdin)

proc competitionAdvance(sc: Scanner): int =
  const spaces = {' ', '\t', '\n', '\x0C', '\r'}
  while true:
    while sc.pos < sc.buf.len and sc.buf[sc.pos] in spaces: sc.pos.inc
    if sc.pos < sc.buf.len: break
    doAssert sc.file != nil, "Scanner: 入力にトークンが残っていない"
    sc.pos = 0
    var found = false
    try: found = sc.file.readLine(sc.buf)
    except IOError as e: raise newException(AssertionDefect, "Scanner: 行を読めない: " & e.msg)
    doAssert found, "Scanner: トークンが残っていないまま EOF に達した"
  result = sc.pos
  while sc.pos < sc.buf.len and sc.buf[sc.pos] notin spaces: sc.pos.inc

proc nextToken*(sc: Scanner): string =
  ## 次のトークンを、変換せずに文字列のまま返す。残っていなければ `Defect`。
  let start = sc.competitionAdvance
  sc.buf[start ..< sc.pos]

proc competitionStrtof(s: cstring; rest: pointer): cfloat {.importc: "strtof", header: "<stdlib.h>".}

proc competitionParseInteger[T](t: typedesc[T]; s: openArray[char]): T =
  let negative = T is SomeSignedInt and s.len > 0 and s[0] == '-'
  let limit = uint64(high(T)) + uint64(negative)
  let first = int(negative or s.len > 0 and s[0] == '+')
  if first == s.len: raise newException(ValueError, "数字がない")
  var r = 0'u64
  for i in first ..< s.len:
    if s[i] notin {'0' .. '9'}: raise newException(ValueError, "数字でない文字がある")
    let d = uint64(ord(s[i]) - ord('0'))
    if i >= 18 and r > (limit - d) div 10: raise newException(ValueError, "範囲外の値")
    r = r * 10 + d
  if r > limit: raise newException(ValueError, "範囲外の値")
  cast[T](if negative: 0'u64 - r else: r)

proc parse*[T: SomeInteger](t: typedesc[T]; s: openArray[char]): T =
  ## 文字列 `s` を 10 進の整数として読み、`T` で返す。先頭に `+`、符号付きの型では `-` も書ける。
  ##
  ## 書式の誤りと範囲外は `ValueError`。`Natural` などの範囲型は、その範囲に入るかも確かめる。
  when T is system.range:
    let x = competitionParseInteger(rangeBase(T), s)
    if x < rangeBase(T)(low(T)) or x > rangeBase(T)(high(T)): raise newException(ValueError, "範囲外の値")
    T(x)
  else: competitionParseInteger(T, s)

proc competitionIsFloat(s: openArray[char]): bool =
  ## 符号の後が `inf`・`infinity`・`nan`（大文字小文字は問わない）か、仮数部に数字のある 10 進表記か。
  var i = int(s.len > 0 and s[0] in {'+', '-'})
  for word in ["inf", "infinity", "nan"]:
    if s.len - i == word.len:
      var same = true
      for k, c in word: same = same and s[i + k] in {c, chr(ord(c) - 32)}
      if same: return true
  template digits: int =
    let first = i
    while i < s.len and s[i] in {'0' .. '9'}: inc i
    i - first
  var count = digits
  if i < s.len and s[i] == '.':
    inc i
    count += digits
  if count == 0: return false
  if i < s.len and s[i] in {'e', 'E'}:
    inc i
    if i < s.len and s[i] in {'+', '-'}: inc i
    if digits == 0: return false
  i == s.len

proc parse*[T: SomeFloat](t: typedesc[T]; s: openArray[char]): T =
  ## 文字列 `s` を浮動小数として読み、`T` で表せる最も近い値を返す。`inf`・`infinity`・`nan` も読める。
  ##
  ## 書式の誤りは `ValueError`。浮動小数の範囲型は使えない。
  when T is system.range: {.error: "浮動小数の範囲型は読めない".}
  if not competitionIsFloat(s): raise newException(ValueError, "浮動小数でない")
  when T is float32:
    var token = newString(s.len)
    for i, c in s: token[i] = c
    competitionStrtof(token.cstring, nil)
  else:
    ## 標準の手続きは `infinity` を読めない。
    if s[^1] in {'y', 'Y'}: return if s[0] == '-': -Inf else: Inf
    var x: BiggestFloat
    discard parseBiggestFloat(s, x)
    T(x)

proc parse*(t: typedesc[char]; s: openArray[char]): char =
  ## 文字列 `s` を 1 バイトの文字として返す。長さが 1 でなければ `ValueError`。
  if s.len != 1: raise newException(ValueError, "1 文字でない")
  s[0]

proc parse*(t: typedesc[bool]; s: openArray[char]): bool =
  ## 文字列 `s` が `true` か `false` のとき、その真偽値を返す。それ以外は `ValueError`。
  if s == "true": return true
  if s != "false": raise newException(ValueError, "true でも false でもない")

proc parse*(t: typedesc[string]; s: openArray[char]): string =
  ## 文字列 `s` をそのまま返す。
  result = newString(s.len)
  for i, c in s: result[i] = c

proc competitionRead[T, R](sc: Scanner; t: typedesc[T]; r: typedesc[R]): R =
  mixin parse
  let start = sc.competitionAdvance
  template token: untyped = sc.buf.toOpenArray(start, sc.pos - 1)
  try:
    when compiles(parse(T, token)): result = parse(T, token)
    else: result = parse(T, sc.buf[start ..< sc.pos])
  except ValueError as e:
    raise newException(AssertionDefect,
      "Scanner: \"" & sc.buf[start ..< sc.pos] & "\" を " & $T & " として読めない: " & e.msg)

proc read*[T](sc: Scanner; t: typedesc[T]): T =
  ## 次のトークンを `T` に変換して返す。`sc.read(float)`・`sc.read(Fp[998244353])` のように書く。
  ##
  ## トークンが残っていないか、変換できなければ `Defect`。
  ## 独自の型を読むには、失敗したときに `ValueError` を送出する `parse(T, s)` を定義する。`s` は `string` か `openArray[char]`。
  when T is system.range:
    type R = rangeBase(T)
    T(competitionRead(sc, T, R))
  else: competitionRead(sc, T, T)

proc competitionReadSeq[F](sc: Scanner; n: int; f: F): auto =
  doAssert n >= 0, "Scanner: 個数が負"
  result = newSeqOfCap[typeof(f.call(sc))](n)
  for _ in 0 ..< n: result.add f.call(sc)

template readSeq*(sc: Scanner; n: int; f: untyped): untyped =
  ## `f(sc)` を `n` 回呼び、戻り値を呼んだ順に並べた `seq` を返す。`n = 0` なら何も読まない。
  ##
  ## ```nim
  ## let sc = initScanner("ab cd 1 2 2 3")
  ## doAssert sc.readSeq(2, s => s.nextString) == @["ab", "cd"]
  ## doAssert sc.readSeq(2, s => (s.nextInt1, s.nextInt1)) == @[(0, 1), (1, 2)]
  ## ```
  competitionReadSeq(sc, n, lam(f, Scanner))

proc nextInt*(sc: Scanner): int =
  ## 次のトークンを `int` として読んで返す。トークンが残っていないか、変換できなければ `Defect`。
  sc.read(int)

proc nextInt1*(sc: Scanner): int =
  ## 次のトークンを整数として読み、1 を引いて返す。1 始まりの番号を 0 始まりに直すのに使う。1 未満か、整数でなければ `Defect`。
  result = sc.nextInt
  if result < 1: raise newException(AssertionDefect, "Scanner: nextInt1 で読んだ値が 1 未満: " & $result)
  result.dec

proc nextFloat*(sc: Scanner): float =
  ## 次のトークンを `float` として読んで返す。トークンが残っていないか、変換できなければ `Defect`。
  sc.read(float)

proc nextChar*(sc: Scanner): char =
  ## 次のトークンを 1 文字（1 バイト）として読んで返す。残っていないか、2 文字以上なら `Defect`。
  sc.read(char)

proc nextString*(sc: Scanner): string =
  ## 次のトークンを文字列で返す。残っていなければ `Defect`。
  sc.nextToken

proc ints*(sc: Scanner; n: int): seq[int] =
  ## 次の `n` 個のトークンを `int` として読み、順に並べて返す。トークンが足りないか、変換できなければ `Defect`。
  sc.readSeq(n, s => s.nextInt)

proc chars*(sc: Scanner): seq[char] =
  ## 次のトークンを、文字（1 バイトずつ）の列 `seq[char]` で返す。残っていなければ `Defect`。
  @(sc.nextToken)
