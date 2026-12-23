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

macro callFn(id: static int, e, x: typed): untyped = newCall(fns[id], e, x)
template call*[E, T, U; ID: static int](g: Fn[E, T, U, ID], x: T): U = callFn(ID, g.env, x)

const localKinds = {nskVar, nskLet, nskParam, nskForVar, nskResult, nskTemp}
proc defs(n: NimNode, inner: var seq[NimNode]) =
  case n.kind
  of nnkIdentDefs, nnkVarTuple, nnkForStmt:
    for i in 0 ..< n.len - 2:
      let d = if n[i].kind == nnkPragmaExpr: n[i][0] else: n[i]
      if d.kind == nnkSym: inner.add d
  of RoutineNodes:
    if n.len > 7 and n[7].kind == nnkSym: inner.add n[7]
  else: discard
  for c in n: defs(c, inner)
proc uses(n: NimNode, inner: seq[NimNode], caps: var seq[NimNode]) =
  case n.kind
  of nnkSym:
    if n.symKind in localKinds and n notin inner and n notin caps: caps.add n
  of nnkDotExpr: uses(n[0], inner, caps)
  of nnkTypeSection, nnkTypeOfExpr: discard
  of RoutineNodes: uses(n.body, inner, caps)
  of nnkIdentDefs, nnkVarTuple: uses(n[^1], inner, caps)
  of nnkObjConstr:
    for i in 1..<n.len: uses(n[i], inner, caps)
  of nnkExprColonExpr: uses(n[1], inner, caps)
  else:
    for c in n: uses(c, inner, caps)
proc collect(n: NimNode, inner, caps: var seq[NimNode]) =
  defs(n, inner); uses(n, inner, caps)

template byVal*(x: untyped): bool = supportsCopyMem(typeof(x))

proc toFn*[E, T, U](env: E, f: proc(e: E, x: T): U {.nimcall.}, id: static int): Fn[E, T, U, id] {.inline.} = Fn[E, T, U, id](env: env)
macro register(f: typed): untyped =
  result = newLit(fns.len)
  fns.add f

type
  ByVal*[T] = object
    v* {.cursor.}: T
  ByRef*[T] = object
    p*: ptr T
  ByView*[T] = object
    p*: ptr UncheckedArray[T]
    n*: int
template small*(T: typedesc): bool = sizeof(T) <= 24
template capVar*(x: typed): untyped = ByRef[typeof(x)](p: addr x)
template capLet*(x: typed): untyped =
  when x is openArray and x isnot (seq|string|array):
    ByView[typeof(x[0])](p: cast[ptr UncheckedArray[typeof(x[0])]](if x.len > 0: x[0].unsafeAddr else: nil), n: x.len)
  elif small(typeof(x)): ByVal[typeof(x)](v: x)
  else: ByRef[typeof(x)](p: addr x)
proc bindCap(id, e, fld: NimNode, mutable: bool): NimNode =
  # 外側のラムダの環境を同名で差し替えられるよう、環境の名前は展開時に解決する
  let byRef = quote do:
    template `id`: untyped {.used, dirty.} =
      mixin `e`
      `e`.`fld`.p[]
  if mutable: return byRef
  result = quote do:
    when `e`.`fld` is ByVal:
      let `id` {.used, cursor.} = `e`.`fld`.v
    elif `e`.`fld` is ByView:
      template `id`: untyped {.used, dirty.} =
        mixin `e`
        toOpenArray(`e`.`fld`.p, 0, `e`.`fld`.n - 1)
    else:
      `byRef`

proc destructure(pat, src: NimNode, outp: NimNode) =
  var i = 0
  for c in pat:
    let e = nnkBracketExpr.newTree(src, newLit(i))
    if c.kind in {nnkPar, nnkTupleConstr}: destructure(c, e, outp)
    elif not c.eqIdent("_"):
      outp.add nnkLetSection.newTree(newIdentDefs(nnkPragmaExpr.newTree(c, nnkPragma.newTree(ident"used")), newEmptyNode(), e))
    inc i

const uniq = CacheCounter"competition.env"
macro build(T: typedesc, x, body: untyped, probe: typed): untyped =
  var inner, cs: seq[NimNode]
  collect(probe, inner, cs)
  uniq.inc
  let e = ident("competitionEnv" & $uniq.value)
  let fn = genSym(nskProc, "fn"); let env = genSym(nskLet, "env")
  var tv = nnkTupleConstr.newTree()
  var prelude = newStmtList()
  for i, c in cs:
    let id = ident(c.strVal); let fld = ident("c" & $i)
    let mutable = c.symKind in {nskVar, nskResult} or c.getTypeInst.kind == nnkVarTy
    tv.add newColonExpr(fld, newCall(if mutable: bindSym"capVar" else: bindSym"capLet", id))
    prelude.add bindCap(id, e, fld, mutable)
  let px = if x.kind == nnkIdent: x else: ident("competitionArg" & $uniq.value)
  if x.kind != nnkIdent: destructure(x, px, prelude)
  if cs.len == 0: tv = nnkTupleConstr.newTree(newLit(0))
  result = quote do:
    let `env` = `tv`
    proc `fn`(`e`: typeof(`env`), `px`: `T`): auto {.nimcall, codegenDecl: "static inline $# $#$#".} =
      `prelude`
      `body`
    toFn(`env`, `fn`, register(`fn`))
  result = newBlockStmt(result)

macro lam*(T: typedesc, f: untyped): untyped =
  var x, body: NimNode
  if f.kind == nnkInfix and f[0].eqIdent("=>"):
    x = f[1]; body = f[2]
    if x.kind == nnkPar: x = x[0]
  else:
    x = ident"competitionX"; body = newCall(f, x)
  let decl = newStmtList()
  let d = if x.kind == nnkIdent: x else: genSym(nskVar, "d")
  decl.add nnkVarSection.newTree(newIdentDefs(d, T))
  if x.kind != nnkIdent: destructure(x, d, decl)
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
proc mk1*[I, E, T, U; ID: static int](it: I, f: Fn[E, T, U, ID]): MapIter[I, E, T, U, ID] {.inline.} = MapIter[I, E, T, U, ID](it: it, f: f)
proc mk2*[I, E, T; ID: static int](it: I, f: Fn[E, T, bool, ID]): FilterIter[I, E, T, ID] {.inline.} = FilterIter[I, E, T, ID](it: it, f: f)
proc mk3*[I, E, T, U; ID: static int](it: I, f: Fn[E, T, U, ID]): FlatIter[I, E, T, U, ID] {.inline.} = FlatIter[I, E, T, U, ID](it: it, f: f)
template map*(it: Iter, g: untyped): untyped = (let i {.gensym.} = it; mk1(i, lam(itemOf(i), g)))
template filter*(it: Iter, g: untyped): untyped = (let i {.gensym.} = it; mk2(i, lam(itemOf(i), g)))
template flatMap*(it: Iter, g: untyped): untyped = (let i {.gensym.} = it; mk3(i, lam(itemOf(i), g)))
proc sum*[I: Iter](it: I): int {.inline.} =
  mixin items
  for x in it.items: result += x
