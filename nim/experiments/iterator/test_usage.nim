import direct_call

block generic:
  proc g[T](a: seq[T], k: T): int = a.iter.map(x => x * k).map(x => int(x) + a.len).sum
  echo g(@[1, 2], 3), " ", g(@[1'i32, 2], 3'i32), " ", g(@[1, 2], 4)
block nest:
  let g = @[@[1, 2], @[3], @[]]
  echo (0..<3).iter.flatMap(v => g[v].iter.map(u => (v, u))).map((v, u) => v * 10 + u).sum
  echo g.iter.flatMap(r => r.iter.flatMap(x => (0..<x).iter.map(y => x * y + r.len))).sum
  proc f(n: int): int =
    for i in 0..<n:
      let c = i * 2
      result += (0..<n).iter.filter(x => x > c).map(x => (let z = x + c; z * i)).sum
  echo f(5)
block openArrays:
  proc f(a: openArray[int]; b: var seq[int]): int =
    let n = a.len
    (0..<n).iter.map(i => (if i mod 2 == 0: a[i] else: b[i])).sum
  var b = @[5, 6, 7]
  echo f([1, 2, 3], b)
block named:
  proc dbl(x: int): int = x * 2
  echo (0..<3).iter.map(dbl).sum
block stored:
  proc mk(k: int): auto = (0..<4).iter.map(x => x * k)
  let a = mk(3)
  let b = mk(4)
  echo a.sum, " ", b.sum, " ", a.sum
block clo:
  let fs = @[proc(x: int): int = x + 1]
  proc run(f: proc(x: int): int): int = (0..<3).iter.map(x => f(x)).sum
  echo run(fs[0])
