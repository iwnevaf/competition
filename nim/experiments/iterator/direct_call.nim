import std/[macros, macrocache, typetraits]
const fns = CacheSeq"competition.fns"
type
  Fn*[E, T, U; ID: static int] = object
    env*: E
  ViewIter*[T] = object
    p: ptr UncheckedArray[T]
    n: int
  RangeIter* = object
    i, e: int
  MapIter*[I, E, T, U; ID: static int] = object
    it: I
    f: Fn[E, T, U, ID]
  FilterIter*[I, E, T; ID: static int] = object
    it: I
    f: Fn[E, T, bool, ID]
  FlatIter*[I, E, T, J; ID: static int] = object
    it: I
    f: Fn[E, T, J, ID]
  Iter* = ViewIter | RangeIter | MapIter | FilterIter | FlatIter

macro callFn(id: static int, e, x: typed): untyped = (if id < 0: newCall(newPar(e), x) else: newCall(fns[id], e, x))
template call*[E, T, U; ID: static int](g: Fn[E, T, U, ID], x: T): U = callFn(ID, g.env, x)

const localKinds = {nskVar, nskLet, nskParam, nskForVar, nskResult, nskTemp}
proc isLocalProc(n: NimNode): bool =
  {.warning[Deprecated]: off.}
  let i = n.getImpl
  n.owner.symKind in {nskProc, nskFunc, nskIterator, nskMethod, nskConverter} and
    i.kind in RoutineNodes and i[2].kind == nnkEmpty
proc defs(n: NimNode, inner: var seq[NimNode]) =
  case n.kind
  of nnkIdentDefs, nnkVarTuple, nnkForStmt:
    for i in 0 ..< n.len - 2:
      let d = if n[i].kind == nnkPragmaExpr: n[i][0] else: n[i]
      if d.kind == nnkSym: inner.add d
  of RoutineNodes:
    if n[0].kind == nnkSym: inner.add n[0]
    if n.len > 7 and n[7].kind == nnkSym: inner.add n[7]
  of nnkExceptBranch:
    for c in n:
      if c.kind == nnkInfix and c[2].kind == nnkSym: inner.add c[2]
  else: discard
  for c in n: defs(c, inner)
proc uses(n: NimNode, inner: seq[NimNode], caps: var seq[NimNode]) =
  case n.kind
  of nnkSym:
    if (n.symKind in localKinds or (n.symKind in {nskProc, nskFunc} and n.isLocalProc)) and n notin inner and n notin caps: caps.add n
  of nnkDotExpr: uses(n[0], inner, caps)
  of nnkTypeSection, nnkTypeOfExpr: discard
  of RoutineNodes:
    # 本体では仮引数が必ず外側の同名の変数を隠すので、名前で除く
    var cs: seq[NimNode]
    uses(n.body, inner, cs)
    for c in cs:
      var hid = false
      for i in 1 ..< n[3].len:
        for j in 0 ..< n[3][i].len - 2:
          if n[3][i][j].kind in {nnkSym, nnkIdent} and n[3][i][j].eqIdent(c.strVal): hid = true
      if not hid and c notin caps: caps.add c
  of nnkIdentDefs, nnkVarTuple: uses(n[^1], inner, caps)
  of nnkObjConstr:
    for i in 1..<n.len: uses(n[i], inner, caps)
  of nnkExprColonExpr: uses(n[1], inner, caps)
  else:
    for c in n: uses(c, inner, caps)
proc collect(n: NimNode, inner, caps: var seq[NimNode]) =
  defs(n, inner); uses(n, inner, caps)

template byVal*(x: untyped): bool = supportsCopyMem(typeof(x))

template toFn*(e: typed; T, U: untyped; id: int): untyped = Fn[typeof(e), T, U, id](env: e)
proc fakeArg*[T](): T = discard
macro register(f: typed): untyped =
  result = newLit(fns.len)
  fns.add f

type
  ByVal*[T] = object
    v* {.cursor.}: T
  ByOwn*[T] = object
    v*: T
  ByRef*[T] = object
    p*: ptr T
  ByView*[T] = object
    p*: ptr UncheckedArray[T]
    n*: int
template small*(T: typedesc): bool = sizeof(T) <= 24
template capVar*(x: typed): untyped =
  when x is openArray and x isnot (seq|string|array):
    ByView[typeof(x[0])](p: cast[ptr UncheckedArray[typeof(x[0])]](if x.len > 0: x[0].addr else: nil), n: x.len)
  else: ByRef[typeof(x)](p: addr x)
proc clo*[T: proc](x: T): T {.inline.} = x
template capProc*(x: typed): untyped =
  block:
    type P = typeof(clo(x))
    ByOwn[P](v: x)
template capLet*(x: typed): untyped =
  when x is openArray and x isnot (seq|string|array):
    ByView[typeof(x[0])](p: cast[ptr UncheckedArray[typeof(x[0])]](if x.len > 0: x[0].unsafeAddr else: nil), n: x.len)
  elif typeof(x) is (ref|proc): ByOwn[typeof(x)](v: x)
  elif small(typeof(x)): ByVal[typeof(x)](v: x)
  else: ByRef[typeof(x)](p: addr x)
template capOwn*(x: typed): untyped = ByOwn[typeof(x)](v: x)
proc inLambda(c: NimNode): bool =
  {.warning[Deprecated]: off.}
  let o = c.owner
  o.kind == nnkSym and o.strVal.len >= 13 and o.strVal[0 .. 12] == "competitionFn"
proc bindCap(id, e, fld: NimNode, mutable, isClo: bool): NimNode =
  # 外側のラムダの環境を同名で差し替えられるよう、環境の名前は展開時に解決する
  let byRef = quote do:
    template `id`: untyped {.used, dirty.} =
      mixin `e`
      `e`.`fld`.p[]
  if isClo:
    # 引数付きの呼び出し f(x) も通す
    let ca = ident"competitionArgs"
    return quote do:
      template `id`(): untyped {.used, dirty.} =
        mixin `e`
        `e`.`fld`.p[]
      template `id`(`ca`: varargs[untyped]): untyped {.used, dirty.} =
        mixin `e`
        `e`.`fld`.p[](`ca`)
  if mutable:
    return quote do:
      when `e`.`fld` is ByView:
        template `id`: untyped {.used, dirty.} =
          mixin `e`
          toOpenArray(`e`.`fld`.p, 0, `e`.`fld`.n - 1)
      else:
        `byRef`
  result = quote do:
    when `e`.`fld` is ByVal or `e`.`fld` is ByOwn:
      let `id` {.used, cursor.} = `e`.`fld`.v
    elif `e`.`fld` is ByView:
      template `id`: untyped {.used, dirty.} =
        mixin `e`
        toOpenArray(`e`.`fld`.p, 0, `e`.`fld`.n - 1)
    else:
      `byRef`

proc destructure(pat, src: NimNode, outp: NimNode, real: bool) =
  var i = 0
  for c in pat:
    let e = nnkBracketExpr.newTree(src, newLit(i))
    if c.kind in {nnkPar, nnkTupleConstr}: destructure(c, e, outp, real)
    elif not c.eqIdent("_"):
      let l = nnkLetSection.newTree(newIdentDefs(nnkPragmaExpr.newTree(c, nnkPragma.newTree(ident"used")), newEmptyNode(), e))
      if real:
        outp.add quote do:
          when small(typeof(`e`)): `l`
          else:
            template `c`: untyped {.used, dirty.} = `e`
      else: outp.add l
    inc i

const uniq = CacheCounter"competition.env"
proc hasRoutine(n: NimNode): bool =
  if n.kind == nnkProcDef and n[0].kind == nnkSym and n[0].strVal.len >= 13 and n[0].strVal[0 .. 12] == "competitionFn": return false
  if n.kind in {nnkProcDef, nnkFuncDef, nnkLambda, nnkDo, nnkIteratorDef}: return true
  for c in n:
    if hasRoutine(c): return true
macro build*(T: typedesc, x, body: untyped, probe: typed): untyped =
  var inner, cs: seq[NimNode]
  collect(probe, inner, cs)
  uniq.inc
  let e = ident("competitionEnv" & $uniq.value)
  let fn = genSym(nskProc, "competitionFn"); let env = genSym(nskLet, "env"); let idSym = genSym(nskConst, "id")
  var tv = nnkTupleConstr.newTree()
  var prelude = newStmtList()
  for i, c in cs:
    let id = ident(c.strVal); let fld = ident("c" & $i)
    let mutable = c.symKind in {nskVar, nskResult} or c.getTypeInst.kind == nnkVarTy
    let isClo = mutable and c.getTypeImpl.kind == nnkProcTy
    tv.add newColonExpr(fld, newCall(if c.symKind in {nskProc, nskFunc}: bindSym"capProc" elif mutable: bindSym"capVar" elif c.symKind == nskLet and inLambda(c): bindSym"capOwn" else: bindSym"capLet", id))
    prelude.add bindCap(id, e, fld, mutable, isClo)
  let px = if x.kind == nnkIdent: x else: ident("competitionArg" & $uniq.value)
  if x.kind != nnkIdent: destructure(x, px, prelude, true)
  if cs.len == 0: tv = nnkTupleConstr.newTree(newLit(0))
  if hasRoutine(probe):
    let cl = genSym(nskLet, "cl")
    result = quote do:
      let `env` = `tv`
      let `cl` = proc (`px`: `T`): auto {.closure.} =
        template `e`: untyped {.used.} = `env`
        `prelude`
        block: `body`
      toFn(`cl`, `T`, typeof(`cl`(fakeArg[`T`]())), -1)
    return newBlockStmt(result)
  result = quote do:
    let `env` = `tv`
    proc `fn`(`e`: typeof(`env`), `px`: `T`): auto {.nimcall, inline.} =
      `prelude`
      block: `body`
    toFn(`env`, `T`, typeof(`fn`(`env`, fakeArg[`T`]())), register(`fn`))
  result = newBlockStmt(result)

macro lam*(T: typedesc, f: untyped): untyped =
  var x, body: NimNode
  if f.kind == nnkInfix and f[0].eqIdent("=>"):
    x = f[1]; body = f[2]
    if x.kind == nnkPar: x = x[0]
  elif f.kind in {nnkLambda, nnkStmtListExpr} or (f.kind == nnkHiddenStdConv):
    var l = f
    while l.kind != nnkLambda: l = l[^1]
    body = l[6]
    var ps: seq[NimNode]
    for i in 1 ..< l[3].len:
      for j in 0 ..< l[3][i].len - 2: ps.add ident(l[3][i][j].strVal)
    proc re(n: NimNode): NimNode =
      if n.kind == nnkSym:
        for p in ps:
          if n.eqIdent(p.strVal) and n.symKind in {nskParam, nskUnknown}: return p
        return n
      result = n
      for i in 0 ..< n.len: result[i] = re(n[i])
    body = re(body.copyNimTree)
    if ps.len == 1: x = ps[0]
    else:
      x = nnkTupleConstr.newTree(ps)
  else:
    x = ident"competitionX"; body = newCall(f, x)
  let decl = newStmtList()
  let d = if x.kind == nnkIdent: x else: genSym(nskVar, "d")
  decl.add nnkVarSection.newTree(newIdentDefs(d, T))
  if x.kind != nnkIdent: destructure(x, d, decl, false)
  result = newCall(bindSym"build", T, x, body, newBlockStmt(newStmtList(decl, body.copyNimTree)))

iterator items*[T](s: ViewIter[T]): lent T {.inline.} =
  for i in 0..<s.n: yield s.p[i]
iterator items*(s: RangeIter): int {.inline.} =
  for i in s.i..<s.e: yield i
iterator items*[I, E, T, U; ID: static int](s: MapIter[I, E, T, U, ID]): U {.inline.} =
  mixin items
  for x in s.it.items: yield s.f.call(x)
iterator items*[I, E, T; ID: static int](s: FilterIter[I, E, T, ID]): T {.inline.} =
  mixin items
  for x in s.it.items:
    if s.f.call(x): yield x
iterator items*[I, E, T, J; ID: static int](s: FlatIter[I, E, T, J, ID]): auto {.inline.} =
  mixin items
  for x in s.it.items:
    let c = s.f.call(x)
    for y in c.items: yield y
template itemOf*(it: typed): typedesc = typeof(items(it), typeOfIter)
proc iter*[T](a: seq[T]): ViewIter[T] {.inline.} = ViewIter[T](p: cast[ptr UncheckedArray[T]](if a.len > 0: a[0].unsafeAddr else: nil), n: a.len)
proc iter*(a: HSlice[int, int]): RangeIter {.inline.} = RangeIter(i: a.a, e: a.b + 1)
proc mk1*[I, E, T, U; ID: static int](it: sink I, f: sink Fn[E, T, U, ID]): MapIter[I, E, T, U, ID] {.inline.} = MapIter[I, E, T, U, ID](it: it, f: f)
proc mk2*[I, E, T; ID: static int](it: sink I, f: sink Fn[E, T, bool, ID]): FilterIter[I, E, T, ID] {.inline.} = FilterIter[I, E, T, ID](it: it, f: f)
proc mk3*[I, E, T, U; ID: static int](it: sink I, f: sink Fn[E, T, U, ID]): FlatIter[I, E, T, U, ID] {.inline.} = FlatIter[I, E, T, U, ID](it: it, f: f)
template map*(it: Iter, g: untyped): untyped = (let i {.gensym.} = it; mk1(i, lam(itemOf(i), g)))
template filter*(it: Iter, g: untyped): untyped = (let i {.gensym.} = it; mk2(i, lam(itemOf(i), g)))
template flatMap*(it: Iter, g: untyped): untyped = (let i {.gensym.} = it; mk3(i, lam(itemOf(i), g)))
proc sum*[I: Iter](it: I): int {.inline.} =
  mixin items
  for x in it.items: result += x
