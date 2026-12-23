## 同名の Rust 版と Nim 版の提出例に同じ乱択入力（シード固定）を与え、出力が一致することを確かめる。
## 名前（拡張子なし）を引数に書くと、その提出例だけを対象にする。Nim の提出例がまだないものは、生成した入力で Rust 版が動くことだけを確かめる。
##
## 先頭の引数を `large` にすると、大きな入力（`n` = 200,000）を 1 件ずつ与え、出力に加えて CPU 時間（2 回の短い方）を比べる。
##
## Rust 版は `cargo build --release --example` で作る。Rust 版の展開は `cargo test --test problems` が確かめる。
## 出力の空白の違いは無視する。答えが一意でない次の 3 問は、一意に決まる先頭の値（最短距離・直径の長さ）だけを比べる。
## `zero_one_bfs_shortest_path`・`library_checker_shortest_path`・`library_checker_tree_diameter`
import submission_support
import std/[algorithm, os, osproc, random, sequtils, strutils]
from std/posix import getrusage, Rusage, RUSAGE_CHILDREN

const
  e12 = 1_000_000_000_000.int
  e18 = 1_000_000 * e12
  largeSize = 200_000

type
  Compare = enum all, firstValue
  Generator = proc (r: var Rand; n: int): string {.nimcall.}
  Target = object
    name: string
    compare: Compare
    cases: int
    generate: Generator

var targets: seq[Target]

proc text(x: string): string = x
proc text(x: SomeInteger): string = $x
proc text[T](xs: seq[T]): string = xs.mapIt(it.text).join(" ")

template line(xs: varargs[string, text]): string = @xs.filterIt(it.len > 0).join(" ") & "\n"

proc numbers(r: var Rand; n, l, h: int): seq[int] = newSeqWith(n, r.rand(l .. h))

proc value(r: var Rand; bound: int): int =
  ## 絶対値が `bound` 以下の値。同じ値が出やすい小さな範囲と、両端を混ぜる。
  case r.rand(9)
  of 0: r.sample([-bound, bound])
  of 1 .. 5: r.rand(-min(bound, 5) .. min(bound, 5))
  else: r.rand(-bound .. bound)

proc values(r: var Rand; n, bound: int): seq[int] =
  for _ in 0 ..< n: result.add r.value(bound)

proc interval(r: var Rand; n: int; empty = true): (int, int) =
  ## `0 <= l <= r <= n`。`empty` が偽なら `l < r`。
  while true:
    result = (r.rand(n), r.rand(n))
    if result[0] > result[1]: swap(result[0], result[1])
    if empty or result[0] < result[1]: return

proc edges(r: var Rand; n, m: int; weight = -1; base = 0): string =
  ## 自己ループ・多重辺を含む `m` 本の辺。`weight >= 0` なら `0 .. weight` の重みを付ける。
  for _ in 0 ..< m:
    let (u, v) = (r.rand(n - 1) + base, r.rand(n - 1) + base)
    result.add if weight < 0: line(u, v) else: line(u, v, r.rand(weight))

proc tree(r: var Rand; n: int; weight = -1): string =
  ## 頂点番号・辺の順・向きを混ぜた木。直線に近い木も出る。
  var label = toSeq(0 ..< n)
  r.shuffle(label)
  let span = r.sample([1, 3, n])
  var lines: seq[string]
  for v in 1 ..< n:
    var (a, b) = (label[v], label[max(0, v - 1 - r.rand(span - 1))])
    if r.rand(1) == 0: swap(a, b)
    lines.add if weight < 0: line(a, b) else: line(a, b, r.rand(weight))
  r.shuffle(lines)
  lines.join

proc edgeCount(r: var Rand; n: int): int = r.rand(r.sample([1, n, 2 * n]))

proc board(r: var Rand; h, w: int; cells: string): seq[string] =
  for _ in 0 ..< h:
    result.add ""
    for _ in 0 ..< w: result[^1].add r.sample(cells)

proc size(r: var Rand; n: int): (int, int) =
  ## 盤面の大きさ。1 行・1 列も出る。`large` では 1000×1000。
  if n >= largeSize: (1000, 1000) else: (r.rand(1 .. min(n, 60)), r.rand(1 .. min(n, 60)))

template add(id: string; body: untyped; mode = Compare.all; count = 150) =
  targets.add Target(name: id, compare: mode, cases: count, generate: proc (r {.inject.}: var Rand; n {.inject.}: int): string =
    body)

# 代数・整数・探索
add "algebra_additive_min_max": line(n, r.rand(1000)) & line(r.values(n, 1_000_000))
add "chmin_dp": line(n) & line(r.numbers(n, 0, r.sample([3, 1_000_000_000])))
add "integer_gcd_ceil_div": line(r.value(high(int)), r.sample([r.rand(1 .. 12), r.rand(1 .. high(int))]))
add "min_max_range": line(r.values(3, 1_000_000_000))
add "library_checker_pow_of_matrix":
  let size = min(n, 12)
  line(size, r.sample([r.rand(5), r.rand(e18)])) &
    line(r.numbers(size * size, 0, r.sample([1, 998_244_352])))
add "library_checker_matrix_product":
  let (a, b, c) = (r.rand(1 .. min(n, 30)), r.rand(1 .. min(n, 30)), r.rand(1 .. min(n, 30)))
  line(a, b, c) & line(r.numbers(a * b, 0, 998_244_352)) & line(r.numbers(b * c, 0, 998_244_352))
add "library_checker_kth_root_integer":
  var s = line(n)
  for _ in 0 ..< n:
    let k = r.rand(1 .. 64)
    let a = case r.rand(3)
      of 0: high(uint64) - uint64(r.rand(3))
      of 1: uint64(r.rand(10))
      of 2:
        let x = uint64(r.rand(1 .. 1 shl 31))
        x * x - uint64(r.rand(1))
      else: r.next
    s.add line(a, k)
  s

# 列・コレクション
add "collection_updates":
  let q = 2 * n
  var s = line(n, q)
  for _ in 0 ..< q: s.add line(r.rand(n - 1), r.value(1_000_000_000), r.value(1_000_000_000), r.value(1_000_000_000))
  s
add "set_membership":
  let q = 3 * n
  var s = line(n, q)
  for _ in 0 ..< q: s.add line(r.rand(n - 1), r.rand(1))
  s
add "set_counts":
  let q = 3 * n
  let bound = r.sample([n, 1_000_000_000])
  var s = line(q)
  for _ in 0 ..< q: s.add line(r.rand(bound), r.sample([0, r.rand(10_000)]))
  s
add "library_checker_associative_array":
  let q = 3 * n
  let bound = r.sample([n, e18])
  var s = line(q)
  for _ in 0 ..< q:
    s.add if r.rand(1) == 0: line(0, r.rand(bound), r.rand(e18)) else: line(1, r.rand(bound))
  s

proc rangeQueries(r: var Rand; n: int; a: string): string =
  result = line(n, 2 * n) & a
  for _ in 0 ..< 2 * n:
    let (l, h) = r.interval(n)
    result.add line(l, h)

add "library_checker_static_range_count_distinct":
  let a = line(r.numbers(n, 0, r.sample([3, 1_000_000_000])))
  r.rangeQueries(n, a)
add "library_checker_static_range_count_distinct_count_table":
  let a = line(r.numbers(n, 0, r.sample([3, 1_000_000_000])))
  r.rangeQueries(n, a)
add "library_checker_static_range_sum":
  let a = line(r.numbers(n, 0, 1_000_000_000))
  r.rangeQueries(n, a)
add "prefix_sums_count":
  let a = line(r.board(1, n, "abc"))
  r.rangeQueries(n, a)
add "prefix_sums_composite":
  const p = 998_244_353
  var s = line(n, n)
  for _ in 0 ..< n: s.add line(r.sample([1, p - 1, r.rand(1 .. p - 1)]), r.rand(p - 1))
  for _ in 0 ..< n:
    let (l, h) = r.interval(n)
    s.add line(l, h, r.rand(p - 1))
  s
add "yes_no_sorted":
  var a = r.values(n, 1_000_000_000)
  if r.rand(1) == 0: a.sort
  line(n) & line(a)
add "first_index_or_minus_one": line(n, r.value(1_000_000_000)) & line(r.values(n, 1_000_000_000))
add "queries_or_minus_one":
  let n = min(n, 2000)
  line(n, n) & line(r.values(n, 1_000_000)) & line(r.values(n, 1_000_000))

# 区間の集約
add "fenwick_inversion": line(n) & line(r.values(n, 1_000_000_000))
add "fenwick_max_increasing_sum":
  line(n) & line(r.values(n, 1_000_000_000)) & line(r.numbers(n, 1, 1_000_000_000))
add "fenwick_point_updates":
  var s = line(n, 3 * n) & line(r.values(n, 1_000_000_000))
  for _ in 0 ..< 3 * n:
    let kind = r.rand(3)
    let (l, h) = r.interval(n)
    s.add case kind
      of 0, 1: line(kind, r.rand(n - 1), r.value(1_000_000_000))
      of 2: line(2, r.rand(n - 1))
      else: line(3, l, h)
  s
add "segment_tree_range_min":
  var s = line(n, 3 * n) & line(r.values(n, 1_000_000_000))
  for _ in 0 ..< 3 * n:
    let kind = r.rand(3)
    let (l, h) = r.interval(n, empty = false)
    s.add case kind
      of 0, 1: line(kind, r.rand(n - 1), r.value(1_000_000_000))
      of 2: line(2, l, h)
      else: line(3, r.rand(n - 1))
  s

proc pointAdd(r: var Rand; n: int): string =
  result = line(n, 3 * n) & line(r.numbers(n, 0, 1_000_000_000))
  for _ in 0 ..< 3 * n:
    let (l, h) = r.interval(n)
    result.add if r.rand(1) == 0: line(0, r.rand(n - 1), r.rand(1_000_000_000)) else: line(1, l, h)

add "library_checker_point_add_range_sum": r.pointAdd(n)
add "library_checker_point_add_range_sum_fenwick": r.pointAdd(n)
add "library_checker_point_set_range_composite":
  const p = 998_244_353
  var s = line(n, 3 * n)
  for _ in 0 ..< n: s.add line(r.rand(1 .. p - 1), r.rand(p - 1))
  for _ in 0 ..< 3 * n:
    let (l, h) = r.interval(n)
    s.add if r.rand(1) == 0: line(0, r.rand(n - 1), r.rand(1 .. p - 1), r.rand(p - 1)) else: line(1, l, h, r.rand(p - 1))
  s
add "library_checker_unionfind":
  var s = line(n, 2 * n)
  for _ in 0 ..< 2 * n: s.add line(r.rand(1), r.rand(n - 1), r.rand(n - 1))
  s

# 素数・有理数
add("prime_factorize", count = 12, body = (let q = min(20 * n, largeSize); line(q) & line(r.numbers(q, 1, r.sample([100, 10_000_000])))))
add "prime_divisors":
  line(r.sample([r.rand(1 .. 100), r.rand(1 .. e12), 963_761_198_400.int, 999_999_999_989.int, 999_998_000_001.int]))
add "library_checker_enumerate_primes":
  let a = r.rand(1 .. 10)
  line(r.sample([r.rand(1 .. 200), r.rand(1 .. 1_000_000)]), a, r.rand(a - 1))
add "lazy_rational_ratio_sort":
  let bound = r.sample([4, 1_000_000_000])
  var s = line(n)
  for _ in 0 ..< n: s.add line(r.rand(bound), r.rand(1 .. bound))
  s
add "rational_fraction_sum":
  let n = min(n, 1000)
  line(n) & line(r.numbers(n, 1, 40))

# グラフ
add "graph_bfs":
  let m = r.edgeCount(n)
  line(n, m) & r.edges(n, m, base = 1)
add "bfs_distance":
  let m = r.edgeCount(n)
  line(n, m, r.rand(1), r.rand(n - 1)) & r.edges(n, m)
add "bfs_multi_source":
  let (m, k) = (r.edgeCount(n), r.rand(1 .. min(n, 5)))
  line(n, m, k) & line(r.numbers(k, 0, n - 1)) & r.edges(n, m)
add "bfs_shortest_path":
  let m = r.edgeCount(n)
  line(n, m, r.rand(n - 1), r.rand(n - 1)) & r.edges(n, m)
add "bfs_target":
  let m = r.edgeCount(n)
  line(n, m, r.rand(n - 1), r.rand(n - 1)) & r.edges(n, m, 1)
add "zero_one_bfs_distance":
  let m = r.edgeCount(n)
  line(n, m, r.rand(1), r.rand(n - 1)) & r.edges(n, m, 1)
add("zero_one_bfs_shortest_path", mode = firstValue, body = (let m = r.edgeCount(n); line(n, m, r.rand(n - 1), r.rand(n - 1)) & r.edges(n, m, 1)))
add "zero_one_bfs_target":
  let m = r.edgeCount(n)
  line(n, m, r.rand(n - 1), r.rand(n - 1)) & r.edges(n, m, 1)
add "dfs_bipartite":
  let m = r.rand(n)
  line(n, m) & r.edges(n, m)
add "dfs_connected_components":
  let m = r.rand(n)
  line(n, m) & r.edges(n, m)
add "dfs_independent_set": line(n) & line(r.numbers(n, 0, 1_000_000_000)) & r.tree(n)
add "dfs_order":
  let (m, k) = (r.edgeCount(n), r.rand(min(n, 5)))
  line(n, m, r.rand(1), k) & line(r.numbers(k, 0, n - 1)) & r.edges(n, m)
add "dfs_subtree_size": line(n, r.rand(n - 1)) & r.tree(n)
add "dijkstra_distance":
  let m = r.edgeCount(n)
  line(n, m, r.rand(n - 1), r.rand(n - 1)) & r.edges(n, m, r.sample([3, 1_000_000_000]))
add "dijkstra_distances":
  let (m, k) = (r.edgeCount(n), r.rand(1 .. min(n, 5)))
  line(n, m, k) & line(r.numbers(k, 0, n - 1)) & r.edges(n, m, r.sample([3, 1_000_000_000]))
add("library_checker_shortest_path", mode = firstValue, body = (let m = r.edgeCount(n); line(n, m, r.rand(n - 1), r.rand(n - 1)) & r.edges(n, m, r.sample([3, 1_000_000_000]))))
add("library_checker_tree_diameter", mode = firstValue, body = (let n = n + 1; line(n) & r.tree(n, r.sample([3, 1_000_000_000]))))

# グリッド
proc plain(r: var Rand; n: int; cells: string): string =
  let (h, w) = r.size(n)
  line(h, w) & r.board(h, w, cells).join("\n") & "\n"

add "grid_components": r.plain(n, "..#")
add "grid_enclosed": r.plain(n, ".#")
add "grid_mine_count": r.plain(n, "...*")
add "grid_maze":
  let (h, w) = r.size(n + 1)
  var b = r.board(h, w + 1, "...#")
  let s = r.rand(h * (w + 1) - 1)
  let t = (s + r.rand(1 .. h * (w + 1) - 1)) mod (h * (w + 1))
  b[s div (w + 1)][s mod (w + 1)] = 'S'
  b[t div (w + 1)][t mod (w + 1)] = 'G'
  line(h, w + 1) & b.join("\n") & "\n"
add "grid_rotate":
  let (h, w) = r.size(n)
  line(h, w, r.rand(5)) & r.board(h, w, "abc.#").join("\n") & "\n"
add "grid_wall_break":
  let (h, w) = r.size(n)
  var b = r.board(h, w, ".##")
  b[0][0] = '.'
  b[^1][^1] = '.'
  line(h, w) & b.join("\n") & "\n"

# 入出力
add "scanner_grid_query":
  let (h, w) = r.size(n)
  var s = line(h, w) & r.board(h, w, ".#").join("\n") & "\n" & line(n)
  for _ in 0 ..< n: s.add line(r.rand(1 .. h), r.rand(1 .. w))
  s
add "scanner_signed_sum": line(n) & line(r.values(n, e12))
add "library_checker_aplusb": line(r.rand(1_000_000_000), r.rand(1_000_000_000))
add "library_checker_many_aplusb":
  var s = line(n)
  for _ in 0 ..< n: s.add line(r.rand(e18), r.rand(e18))
  s

var args = commandLineParams()
let large = args.len > 0 and args[0] == "large"
if large: args.delete(0)
for a in args:
  if not targets.anyIt(it.name == a): quit("対象の提出例がない: " & a, 2)
for f in walkFiles(nimRoot / "examples" / "*.nim"):
  let name = f.splitFile.name
  if not targets.anyIt(it.name == name) and name != "scanner_guess_number": quit("入力の生成器がない: " & name)
if args.len > 0: targets.keepItIf(it.name in args)
proc ported(t: Target): bool = fileExists(t.name.examplePath)

let work = workDir("compare-rust")
let cargoTarget = getEnv("CARGO_TARGET_DIR", repository / "target")
var commands = @["cargo build --quiet --release --manifest-path " & quoteShell(repository / "Cargo.toml") &
  " --target-dir " & quoteShell(cargoTarget) & targets.mapIt(" --example " & it.name).join]
for t in targets:
  if t.ported: commands.add compileCommand(t.name, work, "cpp")
doAssert commands.runAll, "提出例をコンパイルできない"

proc childrenTime(): float =
  ## 終了した子プロセスの CPU 時間の合計（ミリ秒）。ほかの負荷の影響を受けにくいので、経過時間の代わりに使う。
  var u: Rusage
  doAssert getrusage(RUSAGE_CHILDREN, addr u) == 0
  for t in [u.ru_utime, u.ru_stime]: result += t.tv_sec.float * 1000 + t.tv_usec.float / 1000

if large:
  var failed: seq[string]
  for t in targets:
    var r = initRand(20261223)
    createDir(work / t.name)
    let input = work / t.name / "large.in"
    writeFile(input, t.generate(r, largeSize))
    var best: array[2, float]
    var outputs: array[2, seq[string]]
    for k, exe in [cargoTarget / "release" / "examples" / t.name, work / t.name / "cpp.out"]:
      if k == 1 and not t.ported: break
      let output = work / t.name / "large.out"
      for i in 0 ..< 2:
        let start = childrenTime()
        let code = execCmd("ulimit -t 10; exec " & quoteShell(exe) & " < " & quoteShell(input) & " > " & quoteShell(output))
        let elapsed = childrenTime() - start
        if code != 0: quit(t.name & ": 終了コード " & $code & "（" & exe & " < " & input & "）")
        if i == 0 or elapsed < best[k]: best[k] = elapsed
      outputs[k] = output.readFile.splitWhitespace
      if t.compare == firstValue: outputs[k].setLen 1
    let (rust, nim) = (best[0], best[1])
    if not t.ported: echo t.name, ": Nim の提出例がない（Rust 版 ", rust.formatFloat(ffDecimal, 1), " ms）"
    elif outputs[0] != outputs[1]:
      echo t.name, ": 不一致 ", input
      failed.add t.name
    else:
      echo t.name, ": 一致、Rust ", rust.formatFloat(ffDecimal, 1), " ms、Nim ", nim.formatFloat(ffDecimal, 1), " ms、",
        (nim / rust).formatFloat(ffDecimal, 2), " 倍"
  if failed.len > 0: quit("失敗: " & failed.join(", "))
  echo "ok"
  quit(0)

proc caseDir(t: Target): string = work / t.name / "cases"

commands.setLen 0
for t in targets:
  removeDir(t.caseDir)
  createDir(t.caseDir)
  var r = initRand(20261223)
  for i in 0 ..< t.cases:
    # 小さな入力を多く試し、最後の数件だけ大きくする。
    let n = if i < t.cases - 5: r.rand(1 .. 1 + i mod 12) else: r.rand(200 .. 2000)
    writeFile(t.caseDir / $i & ".in", t.generate(r, n))
  # 終了コードも出力に加えて比べる。暴走は CPU 時間の上限で止める。
  commands.add "cd " & quoteShell(t.caseDir) & " && ulimit -t 10 && for f in *.in; do " &
    quoteShell(cargoTarget / "release" / "examples" / t.name) & " < $f > ${f%.in}.rust; echo \" exit $?\" >> ${f%.in}.rust; " &
    (if t.ported: quoteShell(work / t.name / "cpp.out") & " < $f > ${f%.in}.nim; echo \" exit $?\" >> ${f%.in}.nim; " else: "") &
    "done"
doAssert commands.runAll, "提出例を実行できない"

var failed: seq[string]
for t in targets:
  var bad = -1
  for i in 0 ..< t.cases:
    var outputs: array[2, seq[string]]
    for k, extension in ["rust", "nim"]:
      if k == 1 and not t.ported: break
      let words = readFile(t.caseDir / $i & "." & extension).splitWhitespace
      doAssert words.len >= 2 and words[^2] == "exit"
      outputs[k] = if t.compare == firstValue: words[0 .. 0] & words[^2 .. ^1] else: words
    doAssert outputs[0][^1] == "0", "Rust 版が失敗する入力: " & t.caseDir / $i & ".in"
    if t.ported and outputs[0] != outputs[1]:
      bad = i
      break
  if not t.ported: echo t.name, ": Nim の提出例がない（Rust 版だけ ", t.cases, " 件実行）"
  elif bad < 0: echo t.name, ": ", t.cases, " 件一致"
  else:
    echo t.name, ": 不一致 ", t.caseDir / $bad, ".{in,rust,nim}"
    let input = readFile(t.caseDir / $bad & ".in")
    if input.len <= 1000: echo input
    failed.add t.name
if failed.len > 0: quit("失敗: " & failed.join(", "))
echo "ok"
