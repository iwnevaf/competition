import competition

proc solve(sc: Scanner) =
  let n = sc.nextInt
  var dp = @[0]
  for i in 1 .. n:
    let cost = sc.nextInt
    dp.add high(int)
    for j in max(i - 2, 0) ..< i: chmin(dp[i], dp[j] + cost)
  echo dp[n]

solve(initScanner(stdin.readAll))
