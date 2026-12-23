## 提出例を単一ファイルに展開してコンパイルし、`tests/problems/` のサンプルで確かめる。
## `library_checker_*` はサンプルがなくてもよい（公式ケースは `library_checker.nim` で確かめる）。
## 名前（拡張子なし）を引数に書くと、その提出例だけを対象にする。
import std/[hashes, os, osproc, sequtils, strutils]

const
  root = currentSourcePath().parentDir.parentDir
  flags = "-d:release --opt:speed --multimethods:on --warning[SmallLshouldNotBeUsed]:off --hints:off"

  # 総和が 64 ビットを超えるサンプルは対象外（docs/nim/modules.md の「検証条件」）。
  excluded = ["scanner_signed_sum/over_i64", "scanner_signed_sum/under_i64"]

let modules = block:
  var found: seq[string]
  for line in lines(root / "src" / "competition.nim"):
    if line.startsWith("import competition/"): found.add line.split('/')[1]
  found

proc isInternal(line: string): bool =
  let words = line.splitWhitespace
  words.len == 2 and (words[0] == "import" and words[1].startsWith("competition/") or
    words[0] == "export" and words[1] in modules)

proc expand(answer: string): string =
  for line in answer.readFile.splitLines:
    if line != "import competition":
      result.add line & "\n"
      continue
    for m in modules:
      for l in (root / "src" / "competition" / m & ".nim").lines:
        if not l.strip.startsWith("##") and not l.isInternal: result.add l & "\n"

let work = getTempDir() / "competition-nim-submission-" & $abs(hash(root))
var names, commands: seq[string]
for f in walkFiles(root / "examples" / "*.nim"):
  let name = f.splitFile.name
  if paramCount() > 0 and name notin commandLineParams(): continue
  let code = f.expand
  doAssert "import competition" notin code and not code.splitLines.anyIt(it.strip.startsWith("##"))
  createDir(work / name)
  writeFile(work / name / name & ".nim", code)
  names.add name
  for backend in ["cpp", "c"]:
    commands.add "nim " & backend & " " & flags & " --nimcache:" & quoteShell(work / name / backend) &
      " -o:" & quoteShell(work / name / backend & ".out") & " " & quoteShell(work / name / name & ".nim")
doAssert names.len > 0, "対象がない"
doAssert execProcesses(commands, {poStdErrToStdOut, poUsePath, poEvalCommand},
  n = min(countProcessors(), 6)) == 0, "提出形をコンパイルできない"

for name in names:
  var samples = 0
  for input in walkFiles(root.parentDir / "tests" / "problems" / name / "*.in"):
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
