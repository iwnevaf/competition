## 提出例を単一ファイルに展開してコンパイルし、`tests/problems/` のサンプルで確かめる。
## `library_checker_*` はサンプルがなくてもよい（公式ケースは `library_checker.nim` で確かめる）。
## 名前（拡張子なし）を引数に書くと、その提出例だけを対象にする。
## `competition` で始まる最上位の名前がモジュール間で重複しないことも確かめる。
import submission_support
import std/[math, os, osproc, random, streams, strutils]

## 総和が 64 ビットを超えるサンプルは対象外（docs/nim/modules.md の「検証条件」）。
const excluded = ["scanner_signed_sum/over_i64", "scanner_signed_sum/under_i64"]

for name in commandLineParams():
  if not name.examplePath.fileExists: quit("提出例がない: " & name, 2)
checkUniqueNames()
let work = workDir("submission")
var names, commands: seq[string]
for f in walkFiles(nimRoot / "examples" / "*.nim"):
  let name = f.splitFile.name
  if paramCount() > 0 and name notin commandLineParams(): continue
  names.add name
  for backend in ["cpp", "c"]: commands.add compileCommand(name, work, backend)
doAssert names.len > 0, "対象がない"
doAssert commands.runAll, "提出形をコンパイルできない"

proc guessNumber(exe: string; n, x: int) =
  ## 提出形とパイプでつなぎ、`scanner_guess_number` のジャッジを務める。
  ## 答えを受け取るまで標準入力を閉じないので、提出側が EOF を待つと時間切れになる。
  let label = "N = " & $n & ", x = " & $x
  let p = startProcess("timeout", args = ["5", exe], options = {poUsePath})
  template reply(s: string) =
    p.inputStream.write s & "\n"
    p.inputStream.flush
  reply $n
  var queries = 0
  while true:
    var line = ""
    doAssert p.outputStream.readLine(line), label & ": 答えの前に出力が終わった"
    let words = line.splitWhitespace
    doAssert words.len == 2, label & ": " & line
    let m = words[1].parseInt
    if words[0] == "!":
      doAssert m == x, label & ": " & line
      break
    doAssert words[0] == "?" and m in 1 .. n, label & ": " & line
    queries.inc
    doAssert queries <= 30, label & ": 質問が 30 回を超えた"
    reply if x >= m: ">=" else: "<"
  var rest = ""
  doAssert not p.outputStream.readLine(rest), label & ": 答えの後に出力がある"
  doAssert p.waitForExit == 0, label
  p.close

proc interactive(exe: string): int =
  var cases = @[(1, 1), (2, 1), (2, 2), (10, 1), (10, 10), (10^9, 1), (10^9, 10^9), (10^9, 1 shl 29)]
  var r = initRand(20261220)
  for _ in 0 ..< 50:
    let n = r.rand(1 .. 10^9)
    cases.add (n, r.rand(1 .. n))
  for (n, x) in cases: exe.guessNumber(n, x)
  cases.len

for name in names:
  var samples = 0
  if name == "scanner_guess_number":
    for backend in ["cpp", "c"]: samples = interactive(work / name / backend & ".out")
  for input in walkFiles(repository / "tests" / "problems" / name / "*.in"):
    if name & "/" & input.splitFile.name in excluded: continue
    for backend in ["cpp", "c"]:
      let (output, code) = execCmdEx(quoteShell(work / name / backend & ".out"), input = input.readFile)
      doAssert code == 0, name & " " & input & "\n" & output
      doAssert output.splitWhitespace == input.changeFileExt("out").readFile.splitWhitespace,
        name & " " & input & "\n" & output
    inc samples
  doAssert samples > 0 or name.startsWith("library_checker_"), name & " のサンプルがない"
  echo name, ": ", samples, " サンプル"
echo "ok"
