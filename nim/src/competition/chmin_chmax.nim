proc chmin*[T](target: var T; value: T): bool {.discardable, inline.} =
  ## 比較を 1 回行い、`value < target` なら代入して `true` を返す。
  ##
  ## 同値・比較不能の場合を含め、更新しなければ `false` を返す。`chmin(dp[i], dp[j] + cost)` のように同じ列を参照できる。
  ## `target` の場所を先に決めるので、`value` の式の中で `target` を含む `seq` の長さを変えてはならない。
  mixin `<`
  if value < target:
    target = value
    result = true

proc chmax*[T](target: var T; value: T): bool {.discardable, inline.} =
  ## 比較を 1 回行い、`value > target` なら代入して `true` を返す。
  ##
  ## 同値・比較不能の場合を含め、更新しなければ `false` を返す。`chmax(dp[i], dp[j] + cost)` のように同じ列を参照できる。
  ## `target` の場所を先に決めるので、`value` の式の中で `target` を含む `seq` の長さを変えてはならない。
  mixin `<`
  if target < value:
    target = value
    result = true
