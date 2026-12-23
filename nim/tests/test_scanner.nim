import competition
import std/monotimes
import std/os
import std/posix
import std/random
import std/strutils
import std/times

type Point = object
  x, y: int

proc parse(t: typedesc[Point]; s: string): Point =
  let i = s.find(',')
  if i < 0: raise newException(ValueError, "`,` がない")
  Point(x: parse(int, s[0 ..< i]), y: parse(int, s[i + 1 .. ^1]))

let path = getTempDir() / "competition-test-scanner-" & $getCurrentProcessId()

when defined(useMalloc):
  proc ignoreLeaks() {.importc: "__lsan_disable", cdecl.}
  proc detectLeaks() {.importc: "__lsan_enable", cdecl.}
else:
  template ignoreLeaks() = discard
  template detectLeaks() = discard

template message(body: untyped): string =
  ## `body` が送出した `Defect` のメッセージ。Nim は `Defect` の途中の値を解放しないので、その漏れは数えない。
  block:
    var caught = false
    var text = ""
    ignoreLeaks()
    try: body
    except Defect as e:
      caught = true
      text = e.msg
    detectLeaks()
    doAssert caught, "Defect にならない: " & astToStr(body)
    text

template fails(body: untyped) = discard message(body)

template both(input: string; body: untyped) =
  ## 全体を渡す Scanner と、ファイルから 1 行ずつ読む Scanner の両方で `body` を実行する。
  block:
    let text = input
    for streaming in [false, true]:
      var file: File
      if streaming:
        writeFile(path, text)
        file = open(path)
      let sc {.inject.} = if streaming: initScanner(file) else: initScanner(text)
      body
      if streaming: file.close

proc tokens(sc: Scanner; n: int): seq[string] = sc.readSeq(n, s => s.nextToken)

block emptyAndBlank:
  for input in ["", " ", "\n", " \t\r\n\x0C \n\n"]:
    template check(body: untyped) =
      both(input): fails(body)
    check: discard sc.nextToken
    check: discard sc.read(uint64)
    check: discard sc.nextInt
    check: discard sc.nextInt1
    check: discard sc.nextFloat
    check: discard sc.nextChar
    check: discard sc.nextString
    check: discard sc.chars
    check: discard sc.ints(1)
    check: discard sc.read(string)
    both(input & "1"): fails: discard sc.ints(2)

block separators:
  for input in ["a  b\tc\r\nd\x0Ce", "  a b c d e  ", "\n\na\n\nb\n c\t\n\r\nd e", "a\nb\nc\nd\ne",
      "a b c d e\n", "a\r\nb\r\nc\r\nd\r\ne\r\n", "a\rb\rc\rd\re\r"]:
    both(input):
      doAssert sc.tokens(5) == @["a", "b", "c", "d", "e"], input.escape
      fails: discard sc.nextToken
  both("a\x0Bb c"): doAssert sc.tokens(2) == @["a\x0Bb", "c"]
  both("a\0b c"): doAssert sc.tokens(2) == @["a\0b", "c"]

block nonAscii:
  both("あい う\u3000え"):
    doAssert sc.nextToken == "あい"
    doAssert sc.nextString == "う\u3000え"
  both("あい あ"):
    doAssert sc.chars == @"あい" and @"あい".len == 6
    fails: discard sc.nextChar

proc checkInteger(T: typedesc) =
  let input = $low(T) & " " & $high(T) & " 0"
  both(input):
    doAssert (sc.read(T), sc.read(T), sc.read(T)) == (low(T), high(T), T(0)), $T
  both(input): doAssert sc.readSeq(3, s => s.read(T)) == @[low(T), high(T), T(0)], $T
  var above = $high(T)
  above[^1].inc
  var below = if T is SomeSignedInt: $low(T) else: "-1"
  if T is SomeSignedInt: below[^1].inc
  for token in [below, above, above & "0", "1" & '0'.repeat(30), "1.0", "x", "1_0", "+", "-", "--1", "+-1",
      "0x1", "18446744073709551616", "18446744073709551617", "-18446744073709551615", "99999999999999999999"]:
    both(token):
      let text = message: discard sc.read(T)
      doAssert "\"" & token & "\"" in text and $T in text, text
  doAssert initScanner("+7").read(T) == T(7)
  doAssert initScanner('0'.repeat(40) & "12").read(T) == T(12)
  doAssert initScanner("+" & '0'.repeat(40) & $high(T)).read(T) == high(T)
  when T is SomeSignedInt:
    doAssert initScanner("-0").read(T) == T(0)
    doAssert initScanner("-7").read(T) == T(-7)
  else:
    for token in ["-1", "-0"]: both(token): fails: discard sc.read(T)
  both(" \r\n\t"): fails: discard sc.read(T)

block integers:
  checkInteger(int8)
  checkInteger(int16)
  checkInteger(int32)
  checkInteger(int64)
  checkInteger(int)
  checkInteger(uint8)
  checkInteger(uint16)
  checkInteger(uint32)
  checkInteger(uint64)
  checkInteger(uint)
  for x in -40_000 .. 70_000:
    let s = $x
    template check(T: typedesc) =
      if x >= int(low(T)) and x <= int(high(T)): doAssert parse(T, s) == T(x)
      else:
        doAssertRaises(ValueError): discard parse(T, s)
    check(int8)
    check(uint8)
    check(int16)
    check(uint16)

block floatsCharsStrings:
  both("1.5 -0.5 1e9 3 +2.5 .5 5."):
    doAssert sc.readSeq(7, s => s.nextFloat) == @[1.5, -0.5, 1e9, 3.0, 2.5, 0.5, 5.0]
  both("1e-3 1E2 -0 inf -inf nan"):
    doAssert sc.readSeq(5, s => s.nextFloat) == @[1e-3, 100.0, 0.0, Inf, -Inf]
    let x = sc.nextFloat
    doAssert x != x
  both("infinity -Infinity +INF NaN -nan"):
    doAssert (sc.nextFloat, sc.nextFloat, sc.nextFloat) == (Inf, -Inf, Inf)
    for _ in 0 ..< 2:
      let x = sc.nextFloat
      doAssert x != x
  both("infinity -INFINITY"): doAssert (sc.read(float32), sc.read(float32)) == (float32(Inf), float32(-Inf))
  both("-0.0"): doAssert 1 / sc.nextFloat == -Inf
  both("1.e5 .5e1 1.5E+2 007 0e0"): doAssert sc.readSeq(5, s => s.nextFloat) == @[1e5, 5.0, 150.0, 7.0, 0.0]
  for token in [".e5", "+.e5", "-.E1", "e5", "1e5.", "1.5n", "infn", "infinit", "infinityx", "in", "nan1", "+", "1e5e5", "1 ", " 1"]:
    doAssertRaises(ValueError): discard parse(float, token)
    doAssertRaises(ValueError): discard parse(float32, token)
  doAssert not compiles(parse(range[0.0 .. 1.0], "0.5"))
  ## `Fp` のトークン。桁数に上限はない。
  let digits = "9".repeat(100_000)
  both("-1 " & digits & " 5"):
    doAssert sc.read(Fp[998244353]).value == 998244352
    doAssert sc.read(Fp[998244353]) == parse(Fp[998244353], digits) and sc.nextInt == 5
  for token in ["-", "1x", "1.0"]: both(token): fails: discard sc.read(Fp[7])
  both("1.5"): doAssert sc.read(float32) == 1.5'f32
  # float64 を経由すると 1 + 2^-24 に丸まり、さらに 1 へ丸まる値。
  both("1.00000005960464477539062500001 -0.1 1e39 1e-46 inf nan"):
    doAssert sc.readSeq(5, s => s.read(float32)) == @[1.00000011920929'f32, -0.1'f32, Inf, 0, Inf]
    let x = sc.read(float32)
    doAssert x != x
  for token in ["x", "1.5x", "0x1p3", "1_0", ""]: doAssertRaises(ValueError): discard parse(float32, token)
  for token in ["x", "1_0", "1.5x", "-", "+", "1e", "1e+", ".", "-.", "1.5.", "--1", "1,5"]: both(token): fails: discard sc.nextFloat
  both("a # 7"): doAssert (sc.nextChar, sc.nextChar, sc.nextChar) == ('a', '#', '7')
  both("ab"):
    let text = message: discard sc.nextChar
    doAssert "\"ab\"" in text and "char" in text, text
  both("hello wörld"): doAssert (sc.nextString, sc.read(string)) == ("hello", "wörld")
  both("true false"): doAssert (sc.read(bool), sc.read(bool)) == (true, false)
  for token in ["True", "1", "yes"]: both(token): fails: discard sc.read(bool)

block subranges:
  type
    Die = range[1 .. 6]
    Small = range[-3'i8 .. 5'i8]
    Byte = range[1'u8 .. 200'u8]
    Wide = range[0'u64 .. high(uint64) - 1]
  both("0 +7 " & $high(int)):
    doAssert (sc.read(Natural), sc.read(Natural), sc.read(Natural)) == (Natural(0), Natural(7), high(Natural))
  both("1 6 -3 5 200 18446744073709551614"):
    doAssert int(sc.read(Positive)) == 1 and int(sc.read(Die)) == 6
    doAssert int(sc.read(Small)) == -3 and int(sc.read(Small)) == 5 and int(sc.read(Byte)) == 200
    doAssert uint64(sc.read(Wide)) == high(uint64) - 1
  for token in ["-5", "-1", $low(int), "9223372036854775808", "x"]:
    both(token):
      let text = message: discard sc.read(Natural)
      doAssert token in text and "Natural" in text, text
  for token in ["0", "-1"]: both(token): fails: discard sc.read(Positive)
  for token in ["0", "7", "-1"]: both(token): fails: discard sc.read(Die)
  for token in ["-4", "6", "128"]: both(token): fails: discard sc.read(Small)
  for token in ["0", "201", "256"]: both(token): fails: discard sc.read(Byte)
  both("18446744073709551615"): fails: discard sc.read(Wide)
  both("3 1 2"): doAssert sc.readSeq(3, s => int(s.read(Positive))) == @[3, 1, 2]

block oneIndexed:
  both("1 2 " & $high(int)): doAssert (sc.nextInt1, sc.nextInt1, sc.nextInt1) == (0, 1, high(int) - 1)
  both("0"):
    let text = message: discard sc.nextInt1
    doAssert "nextInt1" in text, text
  both("-1"): fails: discard sc.nextInt1
  both($low(int)): fails: discard sc.nextInt1

block customType:
  both("3,-4 5,6"):
    doAssert sc.read(Point) == Point(x: 3, y: -4)
    doAssert sc.readSeq(1, s => s.read(Point)) == @[Point(x: 5, y: 6)]
  both("34"):
    let text = message: discard sc.read(Point)
    doAssert "\"34\"" in text and "Point" in text, text

block consumesOnError:
  both("x 5"):
    fails: discard sc.nextInt
    doAssert sc.nextInt == 5

block readSeqOrder:
  both("1 2 3 4 5 6"):
    var calls = 0
    doAssert sc.readSeq(0, _ => (calls.inc; 0)).len == 0 and calls == 0
    doAssert sc.ints(0) == newSeq[int]()
    doAssert sc.readSeq(3, s => (s.nextInt, s.nextInt)) == @[(1, 2), (3, 4), (5, 6)]
  both("a b c"):
    var seen: seq[string]
    doAssert sc.readSeq(3, s => (seen.add s.nextString; seen.len - 1)) == @[0, 1, 2]
    doAssert seen == @["a", "b", "c"]
  both("2 1 2 3"):
    doAssert sc.readSeq(sc.nextInt, _ => sc.nextInt) == @[1, 2]
    doAssert sc.readSeq(1, nextInt) == @[3]
  both("2 2 1 2 3 4"):
    let (h, w) = (sc.nextInt, sc.nextInt)
    doAssert sc.readSeq(h, s => s.ints(w)) == @[@[1, 2], @[3, 4]]
  both("1"): fails: discard sc.ints(-1)

block readSeqChains:
  both("1 2 a bc 3 4 5"):
    let offset = 1
    doAssert sc.readSeq(2, s => s.nextInt).iter.map(x => x + offset).collect == @[2, 3]
    doAssert sc.readSeq(2, s => s.nextString).iter.map(s => s.len).sum == 3
    doAssert sc.readSeq(1, s => s.nextInt * offset).iter.zip(sc.readSeq(2, _ => sc.nextInt)).collect == @[(3, 4)]

block evaluationOrder:
  proc minus(a, b, c: int): int = a * 100 + b * 10 + c
  both("1 2 3 4 1 2 5 6 7 9 4 8 3"):
    doAssert (sc.nextInt, sc.nextInt) == (1, 2)
    doAssert max(sc.nextInt, sc.nextInt) == 4
    let grid = [[0, 1, 2], [3, 4, 5]]
    doAssert grid[sc.nextInt1][sc.nextInt1] == 1
    doAssert minus(sc.nextInt, sc.nextInt, sc.nextInt) == 567
    doAssert sc.nextInt - sc.nextInt == 5
    doAssert [sc.nextInt, sc.nextInt] == [8, 3]
  both("2 5 3 7"):
    var cnt: array[10, int]
    cnt[sc.nextInt1] += sc.nextInt
    doAssert cnt[1] == 5
    cnt[sc.nextInt1] = sc.nextInt
    doAssert cnt[2] == 7
  both("4 0 1 1 2 2 3 3 0"):
    var edges: seq[(int, int)]
    for e in (0 ..< sc.nextInt).iter.map(_ => (sc.nextInt, sc.nextInt)): edges.add e
    doAssert edges == @[(0, 1), (1, 2), (2, 3), (3, 0)]

block sharedReference:
  proc readTwo(sc: Scanner): int = sc.nextInt * 10 + sc.nextInt
  both("1 2 3"):
    let f = proc (): int = sc.readTwo
    doAssert f() == 12 and sc.nextInt == 3

block pipes:
  var fds: array[2, cint]
  doAssert pipe(fds) == 0
  proc send(s: string) = doAssert posix.write(fds[1], s.cstring, s.len) == s.len
  var file: File
  doAssert file.open(FileHandle(fds[0]))
  let sc = initScanner(file)
  ## 書き込み側を開いたままにするので、必要な行より先を読もうとすると alarm で終わる。
  discard alarm(10)
  send "1 2\n"
  doAssert (sc.nextInt, sc.nextInt) == (1, 2)
  send "\n \r\n3 4\nrest\n"
  doAssert sc.nextInt == 3
  doAssert file.readLine == "rest", "必要な行より先を読んだ"
  doAssert sc.nextInt == 4, "同じ行の残りを使う"
  send "5"
  doAssert posix.close(fds[1]) == 0
  doAssert sc.nextInt == 5, "最後の行に改行がなくても読める"
  let text = message: discard sc.nextInt
  doAssert "EOF" in text, text
  discard alarm(0)
  file.close

block readerErrors:
  var file = open(path, fmWrite)
  let sc = initScanner(file)
  let text = message: discard sc.nextInt
  doAssert "行を読めない" in text, text
  file.close

block randomTokens:
  var r = initRand(20261220)
  const separators = [" ", "  ", "\t", "\n", "\r\n", "\n\n", " \r\n\t", "\x0C"]
  for _ in 0 ..< 2000:
    var expected: seq[string]
    var input = ""
    for _ in 0 ..< r.rand(19):
      var token = ""
      case r.rand(2)
      of 0: token = $cast[int64](r.next)
      of 1: token = $r.next
      else:
        for _ in 0 .. r.rand(4): token.add r.sample(["a", "Z", "#", ".", "あ"])
      expected.add token
      input.add r.sample(separators) & token
    if r.rand(1) == 0: input.add r.sample(separators)
    both(input):
      doAssert sc.tokens(expected.len) == expected, input.escape
      fails: discard sc.nextToken

proc checkRandom(T: typedesc; seed: int) =
  var r = initRand(seed)
  const separators = [" ", "\t", "\n", "\r\n", "\n\n", " \r\n\t", "\x0C"]
  for _ in 0 ..< 200:
    var expected: seq[T]
    var input = ""
    for _ in 0 ..< r.rand(29):
      let x = case r.rand(7)
        of 0: low(T)
        of 1: high(T)
        else: cast[T](r.next shr r.rand(63))
      expected.add x
      input.add r.sample(separators) & $x
    both(input): doAssert sc.readSeq(expected.len, s => s.read(T)) == expected, $T & input.escape
    when T is int:
      both(input & " 9"): doAssert sc.ints(expected.len) == expected and sc.nextInt == 9, input.escape

block randomIntegers:
  checkRandom(int8, 1)
  checkRandom(int16, 2)
  checkRandom(int32, 3)
  checkRandom(int64, 4)
  checkRandom(int, 5)
  checkRandom(uint8, 6)
  checkRandom(uint16, 7)
  checkRandom(uint32, 8)
  checkRandom(uint64, 9)
  checkRandom(uint, 10)

block largeInput:
  const n = 2_000_000
  var r = initRand(42)
  var values = newSeq[int](n)
  for x in values.mitems: x = cast[int](r.next)
  let input = values.join("\n")
  let start = getMonoTime()
  let actual = initScanner(input).ints(n)
  let elapsed = getMonoTime() - start
  doAssert actual == values
  ## release ビルドで 1 秒、サニタイザ付きのデバッグビルドで 10 秒。
  doAssert elapsed <= initDuration(seconds = when defined(release): 1 else: 10), $elapsed
  echo n, " 個の int: ", elapsed.inMilliseconds, " ms"

removeFile(path)
