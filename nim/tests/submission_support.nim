## 提出例を単一ファイルに展開してコンパイルする処理。`submission.nim`・`library_checker.nim`・`compare_rust.nim` で使う。
import std/hashes
import std/os
import std/osproc
import std/sequtils
import std/strutils
import std/tables

const
  nimRoot* = currentSourcePath().parentDir.parentDir
  repository* = nimRoot.parentDir
  jobs* = 6
  flags = "-d:release --opt:speed --multimethods:on --warning[SmallLshouldNotBeUsed]:off --hints:off"

let modules = block:
  var found: seq[string]
  for line in lines(nimRoot / "src" / "competition.nim"):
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
      for l in (nimRoot / "src" / "competition" / m & ".nim").lines:
        if not l.strip.startsWith("##") and not l.isInternal: result.add l & "\n"

proc topLevelNames(code: string): seq[string] =
  ## `competition` で始まる最上位の名前（表記の揺れをそろえたもの）。
  const sections = ["type", "const", "let", "var"]
  const routines = ["proc", "func", "template", "macro", "iterator", "converter", "method"]
  var inSection = false
  for line in code.splitLines:
    if line.strip == "" or line.strip.startsWith("#"): continue
    let indent = line.len - line.strip(trailing = false).len
    let words = line.splitWhitespace
    var name = ""
    if indent == 0:
      inSection = words.len == 1 and words[0] in sections
      if words.len > 1 and words[0] in sections or words[0] in routines: name = words[1]
    elif indent == 2 and inSection: name = words[0]
    var i = 0
    while i < name.len and name[i] in IdentChars: inc i
    name = name[0 ..< i].nimIdentNormalize
    if name.startsWith("competition"): result.add name

proc checkUniqueNames*() =
  ## 展開すると 1 つのモジュールになるので、非公開の名前もモジュール間で重複させない。
  var owners: Table[string, string]
  var duplicates: seq[string]
  for m in modules:
    for name in (nimRoot / "src" / "competition" / m & ".nim").readFile.topLevelNames.deduplicate:
      if name in owners: duplicates.add name & "（" & owners[name] & "・" & m & "）"
      else: owners[name] = m
  doAssert owners.len > 100, "名前を集められない"
  doAssert duplicates.len == 0, "モジュール間で重複する名前: " & duplicates.join(", ")

proc workDir*(kind: string): string =
  ## 作業ツリーごとに分けた一時ディレクトリ。
  result = getTempDir() / "competition-nim-" & kind & "-" & $abs(hash(nimRoot))
  createDir(result)

proc examplePath*(name: string): string = nimRoot / "examples" / name & ".nim"

proc compileCommand*(name, work, backend: string): string =
  ## 提出例を展開して `work/<name>/` に置き、`work/<name>/<backend>.out` を作るコマンドを返す。
  let code = name.examplePath.expand
  doAssert "import competition" notin code and not code.splitLines.anyIt(it.strip.startsWith("##")), name
  createDir(work / name)
  writeFile(work / name / name & ".nim", code)
  "nim " & backend & " " & flags & " --nimcache:" & quoteShell(work / name / backend) &
    " -o:" & quoteShell(work / name / backend & ".out") & " " & quoteShell(work / name / name & ".nim")

proc runAll*(commands: openArray[string]): bool =
  ## コマンドを並列に実行し、すべて成功したかを返す。出力はそのまま表示する。
  execProcesses(commands, {poUsePath, poEvalCommand, poParentStreams}, n = min(countProcessors(), jobs)) == 0
