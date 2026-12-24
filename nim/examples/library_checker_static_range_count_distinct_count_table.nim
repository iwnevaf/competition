import competition
import std/[algorithm, math]

proc countDistinct(a: seq[int]; queries: seq[(int, int)]): seq[int] =
  let keys = a.countTable.iter.map((key, _) => key).collect
  let ranks = a.iter.map(x => keys.binarySearch(x)).collect
  let width = max(1, int(a.len.float / sqrt(max(1, queries.len).float)))
  let order = queries.iter.enumerate.map((i, (l, r)) => (l div width, if l div width mod 2 == 0: r else: -r, i)).collect.sorted
  var window = newSeq[int](keys.len)
  var distinctCount, left, right = 0
  template add(i: int) =
    distinctCount += ord(window[ranks[i]] == 0)
    inc window[ranks[i]]
  template remove(i: int) =
    dec window[ranks[i]]
    distinctCount -= ord(window[ranks[i]] == 0)
  result = newSeq[int](queries.len)
  for (_, _, i) in order:
    let (l, r) = queries[i]
    while left > l:
      dec left
      add(left)
    while right < r:
      add(right)
      inc right
    while left < l:
      remove(left)
      inc left
    while right > r:
      dec right
      remove(right)
    result[i] = distinctCount

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  let a = sc.ints(n)
  let queries = sc.readSeq(q, s => (s.nextInt, s.nextInt))
  for x in countDistinct(a, queries): stdout.writeLine x

solve(initScanner(stdin.readAll))
