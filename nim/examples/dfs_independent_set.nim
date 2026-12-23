import competition

proc solve(sc: Scanner) =
  let n = sc.nextInt
  var dp = sc.readSeq(n, s => (skip: 0, take: s.nextInt))
  let tree = Graph.undirected(n, (1 ..< n).iter.map(_ => (sc.nextInt, sc.nextInt))).dfs([0])
  for v in tree.postorder:
    if tree.parent[v].isSome:
      let p = tree.parent[v].get
      dp[p].skip += max(dp[v].skip, dp[v].take)
      dp[p].take += dp[v].skip
  echo max(dp[0].skip, dp[0].take)

solve(initScanner(stdin.readAll))
