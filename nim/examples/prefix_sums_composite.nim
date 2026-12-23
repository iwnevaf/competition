import competition

type Mint = Fp[998244353]

type Affine = object

proc identity(m: Affine): (Mint, Mint) = (one(Mint), zero(Mint))
proc op(m: Affine; f, g: (Mint, Mint)): (Mint, Mint) = (g[0] * f[0], g[0] * f[1] + g[1])
proc inv(m: Affine; f: (Mint, Mint)): (Mint, Mint) =
  let a = f[0].inv
  (a, -f[1] * a)

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  let a = initPrefixSums(sc.readSeq(n, s => (s.read(Mint), s.read(Mint))), Affine())
  for _ in 0 ..< q:
    let (l, r, x) = (sc.nextInt, sc.nextInt, sc.read(Mint))
    let (p, q) = a.fold(l ..< r)
    stdout.writeLine p * x + q

solve(initScanner(stdin.readAll))
