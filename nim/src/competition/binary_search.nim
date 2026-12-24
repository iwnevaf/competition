import std/options
import competition/lambda

template competitionSearchInt(A, B: typedesc): typedesc =
  ## 両端の型から決まる、判定に渡す整数型。
  type
    L = typeof(competitionArgOf(A) + 0)
    R = typeof(competitionArgOf(B) + 0)
  when L is R: L
  elif L is (int | int64) and R is (int | int64): int
  else: {.error: "範囲の両端の型をそろえる".}

template competitionSearchBits(x: untyped): uint64 =
  when x is SomeSignedInt: cast[uint64](int64(x)) else: uint64(x)

proc competitionBoundary[T, F](first, last: T; f: F; right: static bool): Option[T] {.inline.} =
  ## 判定が最初に `right` になる値。空の範囲では判定を呼ばない。
  ##
  ## 残りの候補は `lo .. hi` で、その前の値は `right` でなく、次の値は（あれば）`right` になる。
  var (lo, hi) = (first, last)
  if hi < lo:
    doAssert hi + 1 == lo, "範囲の始端が終端より大きい"
    return
  while true:
    let width = competitionSearchBits(hi) - competitionSearchBits(lo)
    let half = competitionSearchBits(lo) + (width shr 1) + (width and 1)
    let mid = when T is SomeSignedInt: T(cast[int64](half)) else: T(half)
    if f.call(mid) == right:
      result = some(mid)
      if mid == lo: return
      hi = mid - 1
    else:
      if mid == hi: return
      lo = mid + 1

proc competitionFirstTrue[A, B, F](range: HSlice[A, B]; f: F): auto {.inline.} =
  ## `firstTrue` の本体。
  type T = competitionSearchInt(A, B)
  let last = T(range.b)
  let found = competitionBoundary(T(range.a), last, f, true)
  if found.isSome: return found.get
  doAssert last < high(T), "該当する値がなく、範囲の次の値を表せない"
  last + 1

proc competitionLastTrue[A, B, F](range: HSlice[A, B]; f: F): auto {.inline.} =
  ## `lastTrue` の本体。
  type T = competitionSearchInt(A, B)
  let (first, last) = (T(range.a), T(range.b))
  let after = competitionBoundary(first, last, f, false)
  if after.isSome:
    if after.get == first: none(T) else: some(after.get - 1)
  elif last < first: none(T)
  else: some(last)

template firstTrue*[A, B: SomeInteger](range: HSlice[A, B]; f: untyped): untyped =
  ## 範囲内で最初に `f` が真となる値を返す。`firstTrue(l ..< r, x => a[x] >= k)` と書く。
  ##
  ## 判定結果は偽から真の順とする。該当する値がなければ、範囲の次の値（`l ..< r` なら `r`）を返す。
  ## `l .. high(T)` のように次の値を表せない範囲で、該当する値がなければ `Defect`。
  ## 空の範囲では判定を呼ばない。始端が終端より大きい範囲は `Defect`。
  ## 範囲の長さを `n` とすると判定は O(log(n + 1)) 回、追加メモリは O(1)。
  competitionFirstTrue(range, lam(f, competitionSearchInt(A, B)))

template lastTrue*[A, B: SomeInteger](range: HSlice[A, B]; f: untyped): untyped =
  ## 範囲内で最後に `f` が真となる値を返す。`lastTrue(l ..< r, x => x * x <= n)` と書く。
  ##
  ## 判定結果は真から偽の順とする。該当する値がなければ `none` を返す。
  ## 空の範囲では判定を呼ばない。始端が終端より大きい範囲は `Defect`。
  ## 範囲の長さを `n` とすると判定は O(log(n + 1)) 回、追加メモリは O(1)。
  competitionLastTrue(range, lam(f, competitionSearchInt(A, B)))
