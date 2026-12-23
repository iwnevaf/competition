import competition
import std/random

block yesNoValues:
  doAssert yesNo(true) == "Yes" and yesNo(false) == "No"
  doAssert (1 < 2).yesNo == "Yes"
  doAssert [1, 2, 2].iter.all(x => x > 1).yesNo == "No"

proc checkUnsigned(U, S: typedesc) =
  doAssert typeof(none(U).orMinusOne) is S
  doAssert none(U).orMinusOne == S(-1)
  doAssert some(U(0)).orMinusOne == S(0)
  doAssert some(U(1)).orMinusOne == S(1)
  doAssert some(U(high(S))).orMinusOne == high(S)
  doAssert $some(U(high(S))).orMinusOne == $high(S)
  for x in [U(high(S)) + 1, high(U)]:
    doAssertRaises(AssertionDefect): discard some(x).orMinusOne

proc checkSigned(S: typedesc) =
  doAssert typeof(none(S).orMinusOne) is S
  doAssert none(S).orMinusOne == S(-1)
  for x in [low(S), S(-1), S(0), S(1), high(S)]: doAssert some(x).orMinusOne == x

block orMinusOneValues:
  checkUnsigned(uint, int)
  checkUnsigned(uint8, int8)
  checkUnsigned(uint16, int16)
  checkUnsigned(uint32, int32)
  checkUnsigned(uint64, int64)
  checkSigned(int)
  checkSigned(int8)
  checkSigned(int16)
  checkSigned(int32)
  checkSigned(int64)

block orMinusOneSubranges:
  type Byte = range[1'u8 .. 200'u8]
  doAssert typeof(none(Natural).orMinusOne) is int and typeof(none(Byte).orMinusOne) is int8
  doAssert none(Natural).orMinusOne == -1 and some(Natural(0)).orMinusOne == 0
  doAssert some(high(Natural)).orMinusOne == high(int) and none(Positive).orMinusOne == -1
  doAssert some(Byte(127)).orMinusOne == 127 and none(Byte).orMinusOne == -1
  doAssertRaises(AssertionDefect): discard some(Byte(128)).orMinusOne
  doAssert not compiles(none(range[0.0 .. 1.0]).orMinusOne)

block orMinusOneIndex:
  var r = initRand(94)
  for _ in 0 ..< 1000:
    var a: seq[int]
    for _ in 0 .. r.rand(5): a.add r.rand(5)
    let x = r.rand(7)
    doAssert a.iter.position(v => v == x).orMinusOne == a.find(x), $a & " " & $x
    doAssert $a.iter.position(v => v == x).orMinusOne == $a.find(x), $a & " " & $x
