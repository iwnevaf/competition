import std/[macros, typetraits]
type
  Fn*[E, T, U] = object
    env*: E
    f*: proc(e: E, x: T): U {.nimcall.}
  ViewIter*[T] = object
    p: ptr UncheckedArray[T]
    n: int
  RangeIter* = object
    i, e: int
  MapIter*[I, E, T, U] = object
    it: I
    f: Fn[E, T, U]
  FilterIter*[I, E, T] = object
    it: I
    f: Fn[E, T, bool]
  FlatIter*[I, E, T, J] = object
    it: I
    f: Fn[E, T, J]
  Iter* = ViewIter | RangeIter | MapIter | FilterIter | FlatIter

template call*[E, T, U](g: Fn[E, T, U], x: T): U = g.f(g.env, x)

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

proc toFn*[E, T, U](env: E, f: proc(e: E, x: T): U {.nimcall.}): Fn[E, T, U] {.inline.} = Fn[E, T, U](env: env, f: f)

macro build(T: typedesc, x, body: untyped, probe: typed): untyped =
  var inner, cs: seq[NimNode]
  collect(probe, inner, cs)
  let e = genSym(nskParam, "e")
  let envT = genSym(nskType, "Env"); let U = genSym(nskType, "U"); let fn = genSym(nskProc, "fn")
  var tt = nnkTupleTy.newTree(); var tv = nnkTupleConstr.newTree()
  var prelude = newStmtList()
  for i, c in cs:
    let id = ident(c.strVal); let fld = ident("c" & $i)
    let mutable = c.symKind in {nskVar, nskResult} or c.getTypeInst.kind == nnkVarTy
    if mutable:
      tt.add newIdentDefs(fld, quote do: ptr typeof(`id`))
      tv.add newColonExpr(fld, quote do: addr(`id`))
      prelude.add quote do:
        template `id`: untyped {.used.} = `e`.`fld`[]
    else:
      tt.add newIdentDefs(fld, quote do: (when byVal(`id`): typeof(`id`) else: ptr typeof(`id`)))
      tv.add newColonExpr(fld, quote do: (when byVal(`id`): `id` else: addr(`id`)))
      prelude.add quote do:
        template `id`: untyped {.used.} = (when `e`.`fld` is ptr and not (typeof(`e`.`fld`) is typeof(`id`)): `e`.`fld`[] else: `e`.`fld`)
  if cs.len == 0:
    tt = quote do: tuple[]
    tv = nnkTupleConstr.newTree()
  # 自由変数の型を外側で確定してから中で同名テンプレートに置き換える
  prelude = newStmtList()
  for i, c in cs:
    let id = ident(c.strVal); let fld = ident("c" & $i)
    prelude.add quote do:
      template `id`: untyped {.used.} = deref(`e`.`fld`)
  let px = if x.kind == nnkIdent: x else: genSym(nskParam, "x")
  if x.kind != nnkIdent:
    var vt = nnkVarTuple.newTree()
    for c in x: vt.add c
    vt.add newEmptyNode(); vt.add px
    prelude.add nnkLetSection.newTree(vt)
  for i in 0 ..< cs.len:
    let c = cs[i]; let id = ident(c.strVal)
    let mutable = c.symKind in {nskVar, nskResult} or c.getTypeInst.kind == nnkVarTy
    tt[i][1] = if mutable: (quote do: Ref[typeof(`id`)]) else: (quote do: Cap[typeof(`id`)])
    tv[i][1] = if mutable: (quote do: Ref[typeof(`id`)](p: addr `id`)) else: (quote do: capture(`id`))
  result = quote do:
    type `envT` = `tt`
    proc `fn`(`e`: `envT`, `px`: `T`): auto {.nimcall.} =
      `prelude`
      `body`
    let env: `envT` = `tv`
    toFn(env, `fn`)
  result = newBlockStmt(result)

type
  Ref*[T] = object
    p*: ptr T
  Val*[T] = object
    v*: T
  Cap*[T] = (when supportsCopyMem(T): Val[T] else: Ref[T])
template deref*[T](r: Ref[T]): untyped = r.p[]
template deref*[T](r: Val[T]): untyped = r.v
template capture*(x: typed): untyped =
  when supportsCopyMem(typeof(x)): Val[typeof(x)](v: x) else: Ref[typeof(x)](p: addr x)

macro lam*(T: typedesc, f: untyped): untyped =
  ## x => body / (a, b) => body
  doAssert f.kind == nnkInfix and f[0].eqIdent("=>"), "x => ... の形で書く"
  var x = f[1]
  if x.kind == nnkPar: x = x[0]
  let body = f[2]
  let v = genSym(nskVar, "v")
  var decl = newStmtList()
  if x.kind == nnkIdent:
    decl = newStmtList(nnkVarSection.newTree(newIdentDefs(x, T)))
  else:
    var vt = nnkVarTuple.newTree()
    for c in x: vt.add c
    let d = genSym(nskVar, "d")
    decl.add nnkVarSection.newTree(newIdentDefs(d, T))
    vt.add newEmptyNode(); vt.add d
    decl.add nnkLetSection.newTree(vt)
  let probe = newBlockStmt(newStmtList(decl, body.copyNimTree))
  result = newCall(bindSym"build", T, x, body, probe)

iterator items*[T](s: ViewIter[T]): lent T {.inline.} =
  for i in 0..<s.n: yield s.p[i]
iterator items*(s: RangeIter): int {.inline.} =
  for i in s.i..<s.e: yield i
iterator items*[I, E, T, U](s: MapIter[I, E, T, U]): U {.inline.} =
  mixin items
  for x in s.it.items: yield s.f.call(x)
iterator items*[I, E, T](s: FilterIter[I, E, T]): T {.inline.} =
  mixin items
  for x in s.it.items:
    if s.f.call(x): yield x
iterator items*[I, E, T, J](s: FlatIter[I, E, T, J]): auto {.inline.} =
  mixin items
  for x in s.it.items:
    let c = s.f.call(x)
    for y in c.items: yield y
template itemOf*(it: typed): typedesc = typeof(items(it), typeOfIter)
proc iter*[T](a: seq[T]): ViewIter[T] {.inline.} = ViewIter[T](p: cast[ptr UncheckedArray[T]](if a.len > 0: a[0].unsafeAddr else: nil), n: a.len)
proc iter*(a: HSlice[int, int]): RangeIter {.inline.} = RangeIter(i: a.a, e: a.b + 1)
proc mk1*[I, E, T, U](it: I, f: Fn[E, T, U]): MapIter[I, E, T, U] {.inline.} = MapIter[I, E, T, U](it: it, f: f)
proc mk2*[I, E, T](it: I, f: Fn[E, T, bool]): FilterIter[I, E, T] {.inline.} = FilterIter[I, E, T](it: it, f: f)
proc mk3*[I, E, T, U](it: I, f: Fn[E, T, U]): FlatIter[I, E, T, U] {.inline.} = FlatIter[I, E, T, U](it: it, f: f)
template map*(it: Iter, g: untyped): untyped = (let i {.gensym.} = it; mk1(i, lam(itemOf(i), g)))
template filter*(it: Iter, g: untyped): untyped = (let i {.gensym.} = it; mk2(i, lam(itemOf(i), g)))
template flatMap*(it: Iter, g: untyped): untyped = (let i {.gensym.} = it; mk3(i, lam(itemOf(i), g)))
proc sum*[I: Iter](it: I): int {.inline.} =
  mixin items
  for x in it.items: result += x
