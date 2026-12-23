## Nim 版のテストをまとめて実行する。
##
## - 引数なし: `nim c` と `nim cpp` の release ビルド。
## - `asan`: ASan・UBSan 付きのデバッグビルド。
## - `check`: ライブラリ・テスト・提出例の `nim check`。警告があるか、`nim` が異常終了すれば失敗にする。
##
## テストは `iterator_*.nim` のうち下に挙げたものと、`test_*.nim` のすべて。
## 続けて名前（拡張子なし）を書くと、そのファイルだけを対象にする。
import std/[algorithm, hashes, os, osproc, sequtils, strutils]

const
  here = currentSourcePath().parentDir
  iteratorTests = ["iterator_ops", "iterator_copies", "iterator_lambda", "iterator_random", "iterator_random_nested"]
  release = "-d:release --opt:speed --multimethods:on --warning[SmallLshouldNotBeUsed]:off"
  asan = "-d:useMalloc --passC:-fsanitize=address,undefined --passL:-fsanitize=address,undefined " &
    "--passC:-fno-sanitize-recover=undefined"

var names = commandLineParams()
let mode = if names.len > 0 and names[0] in ["asan", "check"]: names[0] else: ""
if mode != "": names.delete(0)
let sanitize = mode == "asan"
let work = getTempDir() / "competition-nim-tests-" & $abs(hash(here))
var tests = @iteratorTests
for path in walkFiles(here / "test_*.nim"): tests.add path.splitFile.name
tests.sort
if names.len > 0 and mode != "check":
  for name in names:
    if name notin tests: quit("テストがない: " & name, 2)
  tests.keepItIf(it in names)
var labels, commands: seq[string]
if mode == "check":
  var unused = names
  for dir in ["src", "tests", "examples"]:
    for path in walkDirRec(here.parentDir / dir):
      if path.endsWith(".nim") and (names.len == 0 or path.splitFile.name in names):
        labels.add path.relativePath(here.parentDir)
        unused.keepItIf(it != path.splitFile.name)
        commands.add "out=$(nim check --hints:off --path:" & quoteShell(here.parentDir / "src") &
          " --nimcache:" & quoteShell(work / "check" / $labels.len) & " " & quoteShell(path) &
          " 2>&1); code=$?; [ -z \"$out\" ] || printf '%s\\n' \"$out\"; " &
          "case \"$out\" in *Warning:*|*Error:*) exit 1;; esac; exit $code"
  if unused.len > 0: quit("ファイルがない: " & unused.join(", "), 2)
else:
  for t in tests:
    for backend in (if sanitize: @["c"] else: @["c", "cpp"]):
      let id = t & "-" & backend & (if sanitize: "-asan" else: "")
      createDir(work / id)
      labels.add id
      commands.add ["nim", backend, "-r", (if sanitize: asan else: release), "--hints:off",
        "--warningAsError:UnusedImport", "--path:" & quoteShell(here.parentDir / "src"),
        "--nimcache:" & quoteShell(work / id / "cache"), "-o:" & quoteShell(work / id / "test"),
        quoteShell(here / t & ".nim")].join(" ")

if commands.len == 0: quit("対象がない", 2)
var failed: seq[string]
proc report(i: int; p: Process) =
  let code = p.peekExitCode
  echo labels[i], ": ", if code == 0: "ok" else: "失敗"
  if code != 0: failed.add labels[i]

discard execProcesses(commands, {poStdErrToStdOut, poUsePath, poEvalCommand, poParentStreams},
  n = min(countProcessors(), 6), afterRunEvent = report)
if failed.len > 0: quit("失敗: " & failed.join(", "))
