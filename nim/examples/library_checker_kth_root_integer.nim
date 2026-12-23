import competition

proc fits(x: uint64; k: int; a: uint64): bool =
  if x <= 1: return x <= a
  var rest = a
  for _ in 0 ..< k:
    rest = rest div x
    if rest == 0: return false
  true

proc solve(sc: Scanner) =
  for _ in 0 ..< sc.nextInt:
    let (a, k) = (sc.read(uint64), sc.nextInt)
    stdout.writeLine lastTrue(0'u64 .. a, x => fits(x, k, a)).get

solve(initScanner(stdin.readAll))
