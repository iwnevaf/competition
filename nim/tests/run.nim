## Nim 版のテストをまとめて実行する。
##
## - 引数なし: `nim c` と `nim cpp` の release ビルド。
## - `asan`: ASan・UBSan 付きのデバッグビルド。
import std/[hashes, os, osproc, strutils]

const
  here = currentSourcePath().parentDir
  tests = ["iterator_ops", "iterator_copies", "iterator_lambda", "iterator_random", "iterator_random_nested"]
  release = "-d:release --opt:speed --multimethods:on"
  asan = "-d:useMalloc --passC:-fsanitize=address,undefined --passL:-fsanitize=address,undefined " &
    "--passC:-fno-sanitize-recover=undefined"

if paramCount() > 1 or paramCount() == 1 and paramStr(1) != "asan": quit("使い方: run [asan]", 2)
let work = getTempDir() / "competition-nim-tests-" & $abs(hash(here))
let sanitize = paramCount() > 0 and paramStr(1) == "asan"
var labels, commands: seq[string]
for t in tests:
  for backend in (if sanitize: @["c"] else: @["c", "cpp"]):
    let id = t & "-" & backend & (if sanitize: "-asan" else: "")
    createDir(work / id)
    labels.add id
    commands.add ["nim", backend, "-r", (if sanitize: asan else: release), "--hints:off",
      "--warningAsError:UnusedImport", "--path:" & quoteShell(here.parentDir / "src"),
      "--nimcache:" & quoteShell(work / id / "cache"), "-o:" & quoteShell(work / id / "test"),
      quoteShell(here / t & ".nim")].join(" ")

var failed: seq[string]
proc report(i: int; p: Process) =
  let code = p.peekExitCode
  echo labels[i], ": ", if code == 0: "ok" else: "失敗"
  if code != 0: failed.add labels[i]

discard execProcesses(commands, {poStdErrToStdOut, poUsePath, poEvalCommand, poParentStreams},
  n = min(countProcessors(), 4), afterRunEvent = report)
if failed.len > 0: quit("失敗: " & failed.join(", "))
