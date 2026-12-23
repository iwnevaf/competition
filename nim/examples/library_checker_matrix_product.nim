import competition

type Mint = Fp[998244353]

proc solve(sc: Scanner) =
  let (n, m, k) = (sc.nextInt, sc.nextInt, sc.nextInt)
  let a = sc.readSeq(n, s => s.readSeq(m, t => Mint.init(t.nextInt)))
  let b = sc.readSeq(m, s => s.readSeq(k, t => Mint.init(t.nextInt)))
  for row in a:
    var c = newSeq[Mint](k)
    for j, x in row:
      for l in 0 ..< k: c[l] += x * b[j][l]
    for l, x in c:
      if l > 0: stdout.write ' '
      stdout.write x
    stdout.write '\n'

solve(initScanner(stdin.readAll))
