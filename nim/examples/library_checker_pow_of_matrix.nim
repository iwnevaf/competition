import competition
import std/strutils

const matrixModulus = 998244353'u64

type MatMul = object
  size: int

proc identity(m: MatMul): seq[uint64] =
  result = newSeq[uint64](m.size * m.size)
  for i in 0 ..< m.size: result[i * m.size + i] = 1

proc dot(row, column: ViewIter[uint64]): uint64 =
  var low, high = 0'u64
  for (x, y) in row.zip(column):
    low += x * y and 0xffff_ffff'u64
    high += x * y shr 32
  ((high mod matrixModulus shl 32) + low) mod matrixModulus

proc op(m: MatMul; a, b: seq[uint64]): seq[uint64] =
  var transposed = newSeq[uint64](a.len)
  for i in 0 ..< m.size:
    for j in 0 ..< m.size: transposed[j * m.size + i] = b[i * m.size + j]
  result = newSeqOfCap[uint64](a.len)
  for row in a.chunks(m.size):
    for column in transposed.chunks(m.size): result.add dot(row, column)

proc solve(sc: Scanner) =
  let (n, e) = (sc.nextInt, sc.nextInt)
  let a = sc.readSeq(n * n, s => s.read(uint64))
  for row in binaryPow(a, e, MatMul(size: n)).chunks(n): stdout.writeLine row.collect.join(" ")

solve(initScanner(stdin.readAll))
