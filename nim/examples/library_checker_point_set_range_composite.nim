import competition

type Mint = Fp[998244353]

type Compose = object

proc identity(m: Compose): (Mint, Mint) = (one(Mint), zero(Mint))
proc op(m: Compose; f, g: (Mint, Mint)): (Mint, Mint) = (f[0] * g[0], g[0] * f[1] + g[1])

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = sc.readSeq(n, s => (s.read(Mint), s.read(Mint))).segmentTree(Compose())
  for _ in 0 ..< q:
    let (kind, x, y, z) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
    if kind == 0: a.set(x, (Mint.init(y), Mint.init(z)))
    else:
      let (s, t) = a.fold(x ..< y)
      stdout.writeLine s * z + t

solve(initScanner(stdin.readAll))
