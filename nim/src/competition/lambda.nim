import std/macros
import std/macrocache
import std/typetraits
from std/sugar import `=>`
export sugar.`=>`

const competitionFns = CacheSeq"competition.fns"
const competitionCount = CacheCounter"competition.count"
const competitionLocals = {nskVar, nskLet, nskParam, nskForVar, nskResult, nskTemp}

type
  Fn*[E, U; ID: static int] = object
    ## `lam` が作る関数。`E` は捕捉した値、`U` は返り値の型、`ID` は手続きの番号。
    env*: E
  CompetitionByVal*[T] = object
    ## 所有せずに持つ値。`seq` などは中身を元の変数と共有する。
    v* {.cursor.}: T
  CompetitionByOwn*[T] = object
    ## 所有する小さな値（`ref`・クロージャ）。
    v*: T
  CompetitionByBox*[T] = object
    ## 所有する値。複製しても中身は共有する。
    r*: ref T
  CompetitionByRef*[T] = object
    ## 変数への参照。
    p*: ptr T
  CompetitionByView*[T] = object
    ## `openArray` への参照。
    p*: ptr UncheckedArray[T]
    n*: int

template competitionIsSmall*(T: typedesc): bool =
  ## 参照ではなく値のまま受け渡す大きさか。
  sizeof(T) <= 24

template competitionIsPlain(T: typedesc): bool =
  ## ヒープを使わない小さな型か。
  supportsCopyMem(T) and sizeof(T) <= 24

template competitionIsOpenArray*(x: typed): bool =
  ## `openArray` か（`seq`・`string`・`array` は除く）。
  x is openArray and x isnot (seq | string | array)

macro competitionCallFn(id: static int; e: typed; args: varargs[typed]): untyped =
  if id < 0: result = newCall(newDotExpr(e, ident"v"))
  else: result = newCall(competitionFns[id], e)
  for a in args: result.add a

template call*[E, U; ID: static int](f: Fn[E, U, ID]; args: varargs[untyped]): untyped =
  ## 関数を呼ぶ。
  competitionCallFn(ID, f.env, args)

template callNoArg*[E, U; ID: static int](f: Fn[E, U, ID]): untyped =
  ## 引数のない関数を呼ぶ。
  competitionCallFn(ID, f.env)

proc competitionNamed(n: NimNode; prefix: string): bool =
  n.kind == nnkSym and n.strVal.len >= prefix.len and n.strVal[0 ..< prefix.len] == prefix

proc competitionOwner(n: NimNode): NimNode =
  {.push warning[Deprecated]: off.}
  result = n.owner
  {.pop.}

proc competitionIsLocalProc(n: NimNode): bool =
  if n.symKind notin {nskProc, nskFunc} or competitionNamed(n, "competitionFn"): return false
  let impl = n.getImpl
  let owner = n.competitionOwner
  owner.kind == nnkSym and owner.symKind in {nskProc, nskFunc, nskIterator, nskMethod, nskConverter} and
    impl.kind in RoutineNodes and impl[2].kind == nnkEmpty

proc competitionIsType(n: NimNode): bool =
  if n.typeKind == ntyTypeDesc: return true
  let t = n.getTypeInst
  t.kind == nnkBracketExpr and t[0].eqIdent("typedesc")

proc competitionDefs(n: NimNode; inner: var seq[NimNode]) =
  template addSym(c: NimNode) =
    let d = if c.kind == nnkPragmaExpr: c[0] else: c
    if d.kind == nnkSym: inner.add d
  case n.kind
  of nnkIdentDefs, nnkForStmt:
    for i in 0 ..< n.len - 2: addSym n[i]
  of nnkVarTuple:
    for i in 0 ..< n.len - 1: addSym n[i]
  of RoutineNodes:
    addSym n[0]
    if n.len > 7: addSym n[7]
  of nnkExceptBranch:
    for c in n:
      if c.kind == nnkInfix: addSym c[2]
  else: discard
  for c in n: competitionDefs(c, inner)

proc competitionUses(n: NimNode; inner: seq[NimNode]; caps: var seq[NimNode]) =
  case n.kind
  of nnkSym:
    if (n.symKind in competitionLocals and not n.competitionIsType or n.competitionIsLocalProc) and
        n notin inner and n notin caps:
      caps.add n
  of nnkDotExpr: competitionUses(n[0], inner, caps)
  of nnkTypeSection, nnkTypeOfExpr: discard
  of RoutineNodes:
    var found: seq[NimNode]
    competitionUses(n.body, inner, found)
    for c in found:
      var hidden = false
      for i in 1 ..< n[3].len:
        for j in 0 ..< n[3][i].len - 2:
          let p = n[3][i][j]
          if p.kind in {nnkSym, nnkIdent} and p.eqIdent(c.strVal): hidden = true
      if not hidden and c notin caps: caps.add c
  of nnkIdentDefs, nnkVarTuple: competitionUses(n[^1], inner, caps)
  of nnkObjConstr:
    for i in 1 ..< n.len: competitionUses(n[i], inner, caps)
  of nnkExprColonExpr, nnkConv, nnkCast: competitionUses(n[1], inner, caps)
  else:
    for c in n: competitionUses(c, inner, caps)

proc competitionHasRoutine(n: NimNode): bool =
  if n.kind == nnkProcDef and competitionNamed(n[0], "competitionFn"): return false
  if n.kind in {nnkProcDef, nnkFuncDef, nnkLambda, nnkDo, nnkIteratorDef}: return true
  for c in n:
    if competitionHasRoutine(c): return true

proc competitionView[T](a: openArray[T]): CompetitionByView[T] {.inline.} =
  CompetitionByView[T](p: cast[ptr UncheckedArray[T]](if a.len > 0: a[0].unsafeAddr else: nil), n: a.len)

proc competitionClosure[T: proc](x: T): T {.inline.} = x

proc competitionBox[T](x: T): CompetitionByBox[T] {.inline.} =
  new result.r
  result.r[] = x

proc competitionValue[T](x: T): T {.inline.} = x

template competitionCapVar(x: typed): untyped =
  when competitionIsOpenArray(x): competitionView(x)
  else: CompetitionByRef[typeof(x)](p: addr x)

template competitionCapProc(x: typed): untyped =
  block:
    type P = typeof(competitionClosure(x))
    CompetitionByOwn[P](v: x)

template competitionCapLet(x: typed): untyped =
  when competitionIsOpenArray(x): competitionView(x)
  elif x is array:
    when competitionIsSmall(typeof(x)): CompetitionByVal[typeof(x)](v: x)
    else: CompetitionByRef[typeof(x)](p: addr x)
  else:
    block:
      type P = typeof(competitionValue(x))
      when P is (ref | proc): CompetitionByOwn[P](v: x)
      elif competitionIsSmall(P): CompetitionByVal[P](v: x)
      else: CompetitionByRef[P](p: addr x)

template competitionCapInner(x: typed): untyped =
  when typeof(x) is (ref | proc): CompetitionByOwn[typeof(x)](v: x)
  elif competitionIsPlain(typeof(x)): CompetitionByVal[typeof(x)](v: x)
  else: competitionBox(x)

proc competitionBind(id, cap: NimNode; isProc, mutable: bool): NimNode =
  if isProc and not mutable:
    return quote do:
      let `id` {.used, cursor.} = `cap`.v
  if isProc:
    let args = ident"competitionArgs"
    return quote do:
      template `id`(): untyped {.used, dirty.} =
        mixin `cap`
        when `cap` is CompetitionByRef: `cap`.p[]
        else: `cap`.v
      template `id`(`args`: varargs[untyped]): untyped {.used, dirty.} =
        mixin `cap`
        when `cap` is CompetitionByRef: `cap`.p[](`args`)
        else: `cap`.v(`args`)
  result = quote do:
    template `id`: untyped {.used, dirty.} =
      mixin `cap`
      when `cap` is CompetitionByRef: `cap`.p[]
      elif `cap` is CompetitionByView: toOpenArray(`cap`.p, 0, `cap`.n - 1)
      elif `cap` is CompetitionByBox: `cap`.r[]
      else: `cap`.v

proc competitionDestructure(pat, src, outp: NimNode; probe, mutable: bool) =
  for i, c in pat:
    let e = nnkBracketExpr.newTree(src, newLit(i))
    if c.kind in {nnkPar, nnkTupleConstr}: competitionDestructure(c, e, outp, probe, mutable)
    elif not c.eqIdent("_"):
      let name = nnkPragmaExpr.newTree(c, nnkPragma.newTree(ident"used"))
      let decl = (if mutable: nnkVarSection else: nnkLetSection).newTree(newIdentDefs(name, newEmptyNode(), e))
      if probe: outp.add decl
      else:
        let alias = quote do:
          template `c`: untyped {.used, dirty.} = `e`
        if mutable: outp.add alias
        else:
          outp.add quote do:
            when competitionIsPlain(typeof(`e`)): `decl`
            else: `alias`

proc competitionReplaceSym(n: NimNode; syms, ids: seq[NimNode]; hit: var seq[bool]): NimNode =
  if n.kind == nnkSym:
    for i, s in syms:
      if s == n:
        hit[i] = true
        return ids[i]
    return n
  result = n
  for i in 0 ..< n.len: result[i] = competitionReplaceSym(n[i], syms, ids, hit)

template competitionSink(T: typedesc): typedesc =
  ## 所有権ごと受け取る引数の型。
  when supportsCopyMem(T): T
  else: sink T

proc competitionTypeOf(t: NimNode): NimNode =
  if t.kind == nnkVarTy or t.kind in {nnkCommand, nnkCall} and t[0].eqIdent("sink"): t[^1] else: t

proc competitionInterpolates(s, name: string): bool =
  var depth = 0
  var word = ""
  for c in s & " ":
    if c in {'a' .. 'z', 'A' .. 'Z', '0' .. '9', '_', '\x80' .. '\xff'}: word.add c
    else:
      if depth > 0 and word.len > 0 and ident(word).eqIdent(name): return true
      word = ""
      if c == '{': depth.inc
      elif c == '}' and depth > 0: depth.dec

proc competitionMentions(n: NimNode; name: string; callable: bool): bool =
  case n.kind
  of nnkSym, nnkIdent, nnkOpenSymChoice, nnkClosedSymChoice: return n.eqIdent(name)
  of nnkStrLit .. nnkTripleStrLit: return competitionInterpolates(n.strVal, name)
  of nnkDotExpr:
    return competitionMentions(n[0], name, callable) or
      (callable or n[1].kind notin {nnkSym, nnkIdent}) and competitionMentions(n[1], name, callable)
  of nnkExprColonExpr, nnkExprEqExpr: return competitionMentions(n[1], name, callable)
  else:
    for c in n:
      if competitionMentions(c, name, callable): return true

proc competitionArgOf*[T](t: typedesc[T]): var T =
  ## 型を調べるための仮の値。評価しない。
  var p: ptr T
  p[]

proc competitionNoReturn(n: NimNode; found: var bool): NimNode =
  if n.kind in RoutineNodes: return n
  if n.kind == nnkInfix and n[0].eqIdent("=>"): return n
  if n.kind == nnkReturnStmt:
    found = true
    let stop = newCall(bindSym"quit", newLit(0))
    return if n[0].kind == nnkEmpty: stop
      else: newStmtList(nnkDiscardStmt.newTree(competitionNoReturn(n[0], found)), stop)
  result = n
  for i in 0 ..< n.len: result[i] = competitionNoReturn(n[i], found)

proc competitionReturnTemp(n: NimNode): NimNode =
  let t = genSym(nskLet, "t")
  newStmtList(newLetStmt(t, n), nnkReturnStmt.newTree(t))

proc competitionReturnLast(n: NimNode): NimNode =
  case n.kind
  of nnkPar, nnkStmtListExpr, nnkStmtList:
    if n.len == 0: return n
    result = n
    result[^1] = competitionReturnLast(n[^1])
    if n.kind == nnkPar: result = result[0]
  of nnkBlockStmt, nnkBlockExpr:
    if n[0].kind != nnkEmpty: return competitionReturnTemp(n)
    result = nnkBlockStmt.newTree(n[0], competitionReturnLast(n[1]))
  else:
    var found = false
    discard competitionNoReturn(n.copyNimTree, found)
    result =
      if not found: nnkReturnStmt.newTree(n)
      elif n.kind in nnkCallKinds + {nnkDotExpr, nnkBracketExpr, nnkDerefExpr, nnkTupleConstr, nnkBracket,
          nnkObjConstr}: competitionReturnTemp(n)
      else: n

proc competitionOverloaded(n, sym: NimNode): bool =
  if n.kind == nnkSym: return n != sym and n.eqIdent(sym.strVal) and n.symKind in {nskProc, nskFunc}
  for c in n:
    if competitionOverloaded(c, sym): return true

proc competitionNeedsClosure(c, probe: NimNode): bool =
  if c.symKind notin {nskProc, nskFunc}: return false
  let def = c.getImpl
  if def.kind in RoutineNodes:
    if def[3][0].kind in {nnkCommand, nnkCall} and def[3][0][0].eqIdent("lent"): return true
    for x in def.pragma:
      if x.eqIdent("discardable"): return true
  competitionOverloaded(probe, c)

macro competitionRegister(f: typed): untyped =
  result = newLit(competitionFns.len)
  competitionFns.add f

macro competitionBuild(voidFlag: static int; types, pats, body: untyped; probe: typed): untyped =
  let isVoid = voidFlag == 1
  var inner, caps: seq[NimNode]
  competitionDefs(probe, inner)
  competitionUses(probe, inner, caps)
  var isClosure = competitionHasRoutine(probe)
  block:
    var kept: seq[NimNode]
    for c in caps:
      if competitionNamed(c, "competition") or competitionMentions(body, c.strVal,
          c.symKind in {nskProc, nskFunc} or c.getTypeImpl.kind == nnkProcTy) and
          not competitionNeedsClosure(c, probe): kept.add c
      else: isClosure = true
    caps = kept
  let fn = genSym(nskProc, "competitionFn")
  let env = genSym(nskLet, "env")
  competitionCount.inc
  let e = ident("competitionEnv" & $competitionCount.value)
  let values = nnkTupleConstr.newTree()
  let prelude = newStmtList()
  var uniqs: seq[NimNode]
  for c in caps:
    if competitionNamed(c, "competitionCap"): uniqs.add ident(c.strVal)
    else:
      competitionCount.inc
      uniqs.add ident("competitionCap" & $competitionCount.value)
  var hit = newSeq[bool](caps.len)
  var syms = caps
  var aliases: seq[NimNode]
  for u in uniqs: aliases.add ident(u.strVal & "Alias")
  var body = competitionReplaceSym(body.copyNimTree, syms, aliases, hit)
  for i, c in caps:
    let fld = ident("c" & $i)
    let cap = uniqs[i]
    if competitionNamed(c, "competitionCap"):
      values.add newColonExpr(fld, c)
      aliases[i] = cap
    else:
      let mutable = c.symKind in {nskVar, nskResult} or c.getTypeInst.kind == nnkVarTy
      let isLocalProc = c.symKind in {nskProc, nskFunc}
      let isInner = c.symKind == nskLet and competitionNamed(c.competitionOwner, "competitionFn")
      values.add newColonExpr(fld, newCall(
        if isLocalProc: bindSym"competitionCapProc"
        elif mutable: bindSym"competitionCapVar"
        elif isInner: bindSym"competitionCapInner"
        else: bindSym"competitionCapLet", if isLocalProc and not hit[i]: ident(c.strVal) else: c))
      let isProc = isLocalProc or c.getTypeImpl.kind == nnkProcTy
      var shadowed = false
      for j, d in caps:
        if j != i and not hit[j] and d.eqIdent(c.strVal): shadowed = true
      if hit[i]: prelude.add competitionBind(aliases[i], cap, isProc, mutable)
      if not (hit[i] and shadowed): prelude.add competitionBind(ident(c.strVal), cap, isProc, mutable)
    prelude.insert 0, quote do:
      let `cap` {.used, cursor.} = `e`.`fld`
  if caps.len == 0: values.add newLit(0)

  let params = nnkFormalParams.newTree(if isVoid: newEmptyNode() else: ident"auto")
  let probeCall = newCall(fn, env)
  let closureCall = newCall(fn)
  for i, t in types:
    let mutable = t.kind == nnkVarTy
    var x = pats[i]
    if x.kind notin {nnkIdent, nnkSym} or x.eqIdent("_"):
      competitionCount.inc
      x = ident("competitionArg" & $competitionCount.value)
      if pats[i].kind in {nnkPar, nnkTupleConstr}:
        competitionDestructure(pats[i], x, prelude, false, mutable)
    let base = competitionTypeOf(t)
    params.add newIdentDefs(x, if mutable or base == t: t else: newCall(bindSym"competitionSink", base))
    let arg = newCall(bindSym"competitionArgOf", base)
    probeCall.add arg
    closureCall.add arg
  body = if isVoid: body else: competitionReturnLast(body)
  let code = newStmtList(prelude, newBlockStmt(body))
  let def = newProc(fn, body = code)
  def[3] = params
  let decl = newStmtList(newLetStmt(env, values))
  if isClosure:
    code.insert 0, quote do:
      let `e` {.cursor.} = `env`
    def.pragma = nnkPragma.newTree(ident"closure")
    let u = newCall(ident"typeof", closureCall)
    decl.add def
    decl.add quote do:
      Fn[CompetitionByOwn[typeof(`fn`)], `u`, -1](env: CompetitionByOwn[typeof(`fn`)](v: `fn`))
  else:
    params.insert 1, newIdentDefs(e, newCall(ident"typeof", env))
    def.pragma = nnkPragma.newTree(ident"nimcall", ident"inline")
    let u = newCall(ident"typeof", probeCall)
    decl.add def
    let register = bindSym"competitionRegister"
    decl.add quote do:
      Fn[typeof(`env`), `u`, `register`(`fn`)](env: `env`)
  result = newBlockStmt(decl)

proc competitionPattern(n: NimNode): NimNode =
  case n.kind
  of nnkExprColonExpr: competitionPattern(n[0])
  of nnkSym, nnkOpenSymChoice, nnkClosedSymChoice, nnkIdent, nnkAccQuoted: ident($n)
  of nnkPar, nnkTupleConstr:
    let t = nnkTupleConstr.newTree()
    for c in n: t.add competitionPattern(c)
    t
  of nnkPragmaExpr: competitionPattern(n[0])
  else:
    error("ラムダの引数は名前か、名前の組で書く", n)

proc competitionNames(n: NimNode; names: var seq[string]) =
  if n.kind == nnkIdent: names.add n.strVal
  else:
    for c in n: competitionNames(c, names)

proc competitionUnbind(n: NimNode; names: seq[string]): NimNode =
  if n.kind in {nnkSym, nnkOpenSymChoice, nnkClosedSymChoice}:
    for p in names:
      if n.eqIdent(p): return ident(p)
    return n
  result = n
  for i in 0 ..< n.len: result[i] = competitionUnbind(n[i], names)

proc competitionLam(isVoid: bool; f, types: NimNode): NimNode =
  var f = f
  while f.kind in {nnkStmtListExpr, nnkStmtList, nnkHiddenStdConv, nnkHiddenSubConv, nnkPar} and
      f.len > 0 and f[^1].kind in {nnkLambda, nnkHiddenStdConv, nnkHiddenSubConv, nnkStmtListExpr, nnkInfix}:
    if f.kind == nnkPar or f[^1].kind != nnkInfix: f = f[^1]
    else: break
  let pats = nnkTupleConstr.newTree()
  var body: NimNode
  if f.kind == nnkInfix and f[0].eqIdent("=>"):
    let p = competitionPattern(f[1])
    if types.len == 1 and not (p.kind == nnkTupleConstr and p.len == 1): pats.add p
    elif p.kind == nnkTupleConstr:
      for c in p: pats.add c
    else: pats.add p
    body = f[2]
  elif f.kind == nnkLambda and f[3][0].kind in {nnkEmpty, nnkIdent, nnkSym} and
      (f[3][0].kind == nnkEmpty or f[3][0].eqIdent("auto")):
    for i in 1 ..< f[3].len:
      for j in 0 ..< f[3][i].len - 2: pats.add competitionPattern(f[3][i][j])
    if types.len == 1 and pats.len > 1:
      let p = pats.copyNimTree
      pats.del(0, pats.len)
      pats.add p
    body = f[6]
  else:
    body = newCall(f)
    for _ in types:
      competitionCount.inc
      let x = ident("competitionArg" & $competitionCount.value)
      pats.add x
      body.add x
  if pats.len != types.len: error("ラムダの引数は " & $types.len & " 個で書く", f)
  var names: seq[string]
  competitionNames(pats, names)
  body = competitionUnbind(body.copyNimTree, names)
  let decl = newStmtList()
  for i, t in types:
    let mutable = t.kind == nnkVarTy
    let isName = pats[i].kind == nnkIdent and not pats[i].eqIdent("_")
    let d = if isName: pats[i] else: genSym(nskVar, "d")
    decl.add nnkVarSection.newTree(newIdentDefs(
      nnkPragmaExpr.newTree(d, nnkPragma.newTree(ident"used")), competitionTypeOf(t)))
    if pats[i].kind == nnkTupleConstr: competitionDestructure(pats[i], d, decl, true, mutable)
  var found = false
  decl.add competitionNoReturn(body.copyNimTree, found)
  if isVoid: decl.add nnkDiscardStmt.newTree(newEmptyNode())
  newCall(bindSym"competitionBuild", newLit(ord(isVoid)), types, pats, body, newBlockStmt(decl))

macro lam*(f: untyped; types: varargs[untyped]): untyped =
  ## ラムダ `x => 式`、手続き、クロージャの変数のどれかを、`f.call(…)` で呼べる関数の値 `Fn` にする。ラムダを受け取る手続きを自作するときに使う。
  ##
  ## `types` には引数の型を並べる。書き換える引数は `var T`、所有権ごと渡す引数は `sink T` と書く。引数がなければ `lam(f)` とし、`f.callNoArg` で呼ぶ。
  let ts = nnkTupleConstr.newTree()
  for t in types: ts.add t
  competitionLam(false, f, ts)

macro lamVoid*(f: untyped; types: varargs[untyped]): untyped =
  ## 値を返さない関数のための `lam`。使い方は `lam` と同じ。
  let ts = nnkTupleConstr.newTree()
  for t in types: ts.add t
  competitionLam(true, f, ts)
