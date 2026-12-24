import competition
import std/[math, random]

type
  Entry = object
    key: int
    id: string
  Row = object
    data: seq[int]
proc `<`(a, b: Row): bool = a.data[0] < b.data[0]
proc `==`(a, b: Entry): bool = a.key == b.key
proc `<`(a, b: Entry): bool = a.key < b.key

proc bounds[T]() =
  var x = high(T)
  doAssert chmin(x, low(T)) and not chmin(x, high(T)) and x == low(T)
  doAssert not chmin(x, low(T)) and not chmax(x, low(T))
  doAssert chmax(x, high(T)) and not chmax(x, low(T)) and x == high(T)

proc ties() =
  var x = Entry(key: 3, id: "original")
  doAssert not chmin(x, Entry(key: 3, id: "min")) and x.id == "original"
  doAssert not chmax(x, Entry(key: 3, id: "max")) and x.id == "original"
  doAssert chmin(x, Entry(key: 2, id: "min")) and x.id == "min"
  doAssert chmax(x, Entry(key: 4, id: "max")) and x.id == "max"

proc floats() =
  var x = 1.0
  doAssert chmin(x, -0.5) and x == -0.5 and chmax(x, 2.5) and x == 2.5
  doAssert not chmin(x, NaN) and not chmax(x, NaN) and x == 2.5
  var nan = NaN
  doAssert not chmin(nan, x) and not chmax(nan, x) and nan.isNaN

proc values() =
  var rng = initRand(1)
  for _ in 0 ..< 10_000:
    let (x, y) = (rng.rand(-128 .. 127), rng.rand(-128 .. 127))
    var (a, b) = (x, x)
    doAssert chmin(a, y) == (y < x) and a == min(x, y), $(x, y)
    doAssert b.chmax(y) == (y > x) and b == max(x, y), $(x, y)

proc sameSequence() =
  var dp = @[3, 10]
  let (i, j, cost) = (1, 0, 2)
  doAssert chmin(dp[i], dp[j] + cost) and dp == @[3, 5]
  doAssert chmax(dp[j], dp[i] + cost) and dp == @[7, 5]
  doAssert chmin(dp[i], dp[i] - 1) and chmax(dp[j], dp[j] + 1) and dp == @[8, 4]
  chmin(dp[0], 1)
  dp[1].chmax 9
  doAssert dp == @[1, 9]
  var words = @["b", "a"]
  doAssert chmin(words[0], words[1]) and words == @["a", "a"]
  words[0].add "x"
  doAssert words == @["ax", "a"]
  var rows = @[Row(data: @[5, 6]), Row(data: @[1, 2])]
  doAssert chmin(rows[0], rows[1]) and rows[0].data == @[1, 2]
  rows[0].data[0] = 9
  doAssert rows[1].data == @[1, 2]

proc evaluation() =
  ## 対象の添字、値の順に 1 回ずつ評価する。Rust 版のマクロとは逆の順になる。
  var log: seq[int]
  var dp = [2, 5]
  proc index(i: int): int =
    log.add i
    i
  doAssert chmin(dp[index(1)], dp[index(0)]) and not chmax(dp[index(0)], dp[index(1)])
  doAssert log == @[1, 0, 0, 1] and dp == [2, 2]

proc widening() =
  var x = 5'i64
  let y = 3
  doAssert chmin(x, y) and chmax(x, 4) and x == 4
  var z = 200'u8
  doAssert chmin(z, 100) and z == 100

bounds[int8]()
bounds[int16]()
bounds[int32]()
bounds[int64]()
bounds[int]()
bounds[uint8]()
bounds[uint16]()
bounds[uint32]()
bounds[uint64]()
bounds[uint]()
ties()
floats()
values()
sameSequence()
evaluation()
widening()
