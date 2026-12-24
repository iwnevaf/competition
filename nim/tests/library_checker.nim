## Library Checker の公式ケースで、Nim の提出例を展開・コンパイルして確かめる。
## 環境変数 `LIBRARY_CHECKER_PROBLEMS` に library-checker-problems の場所を指定する（docs/tools/library-checker.md）。
## 問題 ID か提出例の名前（`library_checker_` を除く）を引数に書くと、それだけを対象にする。提出例がまだないものは表示して飛ばす。
import submission_support
import std/[monotimes, os, osproc, sequtils, strutils, times]

const problems = [
  ("sample", "aplusb", "aplusb", 10),
  ("sample", "many_aplusb", "many_aplusb", 5),
  ("number_theory", "kth_root_integer", "kth_root_integer", 10),
  ("number_theory", "enumerate_primes", "enumerate_primes", 10),
  ("linear_algebra", "matrix_product", "matrix_product", 10),
  ("linear_algebra", "pow_of_matrix", "pow_of_matrix", 5),
  ("data_structure", "static_range_count_distinct", "static_range_count_distinct", 10),
  ("data_structure", "static_range_count_distinct", "static_range_count_distinct_count_table", 10),
  ("data_structure", "associative_array", "associative_array", 5),
  ("data_structure", "static_range_sum", "static_range_sum", 5),
  ("data_structure", "point_add_range_sum", "point_add_range_sum", 5),
  ("data_structure", "point_add_range_sum", "point_add_range_sum_fenwick", 5),
  ("data_structure", "point_set_range_composite", "point_set_range_composite", 5),
  ("data_structure", "unionfind", "unionfind", 5),
  ("tree", "tree_diameter", "tree_diameter", 5),
  ("graph", "shortest_path", "shortest_path", 5)]

let root = getEnv("LIBRARY_CHECKER_PROBLEMS")
if root == "": quit("LIBRARY_CHECKER_PROBLEMS に library-checker-problems の場所を指定する", 2)
let args = commandLineParams()
for a in args:
  if not problems.anyIt(a in [it[1], it[2]]): quit("対象の問題がない: " & a, 2)
let work = workDir("library-checker")

var targets = problems.filterIt(args.len == 0 or it[1] in args or it[2] in args)
for (_, _, label, _) in targets:
  if not fileExists(examplePath("library_checker_" & label)): echo label, ": 提出例がないので飛ばす"
targets.keepItIf(fileExists(examplePath("library_checker_" & it[2])))
if targets.len == 0: quit("対象の提出例がない", 2)
var commands: seq[string]
for (_, _, label, _) in targets: commands.add compileCommand("library_checker_" & label, work, "cpp")
doAssert commands.runAll, "提出形をコンパイルできない"

proc run(exe, input, output: string; limit: int): (int, Duration) =
  ## 時間切れなら終了コードを -1 とする。
  let start = getMonoTime()
  let p = startProcess("exec " & quoteShell(exe) & " < " & quoteShell(input) & " > " & quoteShell(output),
    options = {poEvalCommand, poParentStreams})
  while p.peekExitCode == -1 and getMonoTime() - start < initDuration(seconds = limit): sleep(1)
  result = (p.peekExitCode, getMonoTime() - start)
  if result[0] == -1: p.kill
  discard p.waitForExit
  p.close

for (category, problem, label, limit) in targets:
  let dir = root / category / problem
  var cases = 0
  var slowest = ("", DurationZero)
  for input in walkFiles(dir / "in" / "*.in"):
    let name = input.splitFile.name
    let expected = dir / "out" / name & ".out"
    let actual = work / label & ".out"
    let (code, elapsed) = run(work / "library_checker_" & label / "cpp.out", input, actual, limit)
    if code == -1: quit(label & " " & name & ": 時間制限 " & $limit & " 秒を超えた")
    if code != 0: quit(label & " " & name & ": 終了コード " & $code)
    let (message, verdict) = execCmdEx([dir / "checker", input, actual, expected].mapIt(it.quoteShell).join(" "))
    if verdict != 0: quit(label & " " & name & ": 公式チェッカーが失敗した\n" & message)
    if elapsed > slowest[1]: slowest = (name, elapsed)
    cases.inc
  if cases == 0: quit(label & ": 公式ケースがない（" & dir & "）")
  echo label, ": ", cases, " ケース成功、最長 ", slowest[1].inMilliseconds, " ms（", slowest[0], "）"
echo "ok"
