import std/parseutils
import std/typetraits
import competition/lambda

type Scanner* = ref object
  ## 空白（スペース・`\t`・`\n`・`\x0C`・`\r`）で区切られたトークンを先頭から順に読む。
  buf: string
  pos: int
  file: File

proc initScanner*(input: sink string): Scanner =
  ## 入力全体を受け取る。提出コードでは `initScanner(stdin.readAll)` と書く。
  Scanner(buf: input)

proc initScanner*(file: File): Scanner =
  ## `file` から、トークンが必要になったときだけ 1 行ずつ読み足す。
  Scanner(file: file)

proc interactiveScanner*(): Scanner =
  ## 標準入力を 1 行ずつ読む。インタラクティブ問題で使う。
  ## 出力には 1 行ごとに flush する `echo` を使う（`stdout.writeLine` は flush しない）。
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
  ## 次のトークンを返し、読み取り位置を進める。残っていなければ `Defect`。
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
  ## 10 進の整数を読む。先頭に `+`、符号付きの型では `-` も書ける。書式の誤りと範囲外は `ValueError`。
  ## `Natural` などの範囲型は元の整数型として読み、範囲を確かめる。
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
  ## 浮動小数を、`T` で表せる最も近い値として読む。`inf`・`infinity`・`nan` も読める。書式の誤りは `ValueError`。浮動小数の範囲型は使えない。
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
  ## 1 バイトの文字を読む。長さが 1 でなければ `ValueError`。
  if s.len != 1: raise newException(ValueError, "1 文字でない")
  s[0]

proc parse*(t: typedesc[bool]; s: openArray[char]): bool =
  ## `true` か `false` を読む。それ以外は `ValueError`。
  if s == "true": return true
  if s != "false": raise newException(ValueError, "true でも false でもない")

proc parse*(t: typedesc[string]; s: openArray[char]): string =
  ## 文字列をそのまま返す。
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
  ## 次のトークンを `parse(T, s)` で変換する。独自の型では、`string` か `openArray[char]` を受け取り、失敗で `ValueError` を送出する `parse` を多重定義する。
  ## 変換に失敗したら、トークンと型名を含むメッセージの `Defect`。
  when T is system.range:
    type R = rangeBase(T)
    T(competitionRead(sc, T, R))
  else: competitionRead(sc, T, T)

proc competitionReadSeq[F](sc: Scanner; n: int; f: F): auto =
  doAssert n >= 0, "Scanner: 個数が負"
  result = newSeqOfCap[typeof(f.call(sc))](n)
  for _ in 0 ..< n: result.add f.call(sc)

template readSeq*(sc: Scanner; n: int; f: untyped): untyped =
  ## `f(sc)` を `n` 回呼んだ結果を、呼んだ順に並べる。`sc.readSeq(h, s => s.nextString)` のように使う。
  competitionReadSeq(sc, n, lam(f, Scanner))

proc nextInt*(sc: Scanner): int =
  ## `int` を読む。
  sc.read(int)

proc nextInt1*(sc: Scanner): int =
  ## 1 始まりの値を読んで 0 始まりにする。1 未満の値なら `Defect`。
  result = sc.nextInt
  if result < 1: raise newException(AssertionDefect, "Scanner: nextInt1 で読んだ値が 1 未満: " & $result)
  result.dec

proc nextFloat*(sc: Scanner): float =
  ## `float` を読む。
  sc.read(float)

proc nextChar*(sc: Scanner): char =
  ## 1 文字（1 バイト）のトークンを読む。2 文字以上なら `Defect`。
  sc.read(char)

proc nextString*(sc: Scanner): string =
  ## トークンを文字列として読む。
  sc.nextToken

proc ints*(sc: Scanner; n: int): seq[int] =
  ## `int` を `n` 個読む。
  sc.readSeq(n, s => s.nextInt)

proc chars*(sc: Scanner): seq[char] =
  ## 次のトークンを文字（1 バイトずつ）の列にする。
  @(sc.nextToken)
