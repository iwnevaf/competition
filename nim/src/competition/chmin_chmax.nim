proc chmin*[T](target: var T; value: T): bool {.discardable, inline.} =
  ## `target` を、`value` の方が小さければ `value` に置き換え、置き換えたかを返す。
  ##
  ## 等しいときや、`NaN` のように比較できないときは変えずに `false` を返す。比較は 1 回だけ行う。
  ##
  ## 戻り値は使わなくてもよい。`target` の式を `value` より先に評価する（Rust 版のマクロとは逆）。`value` の式の中で、`target` を含む `seq` の長さを変えてはならない。
  ##
  ## ```nim
  ## var dp = @[0, 100]
  ## chmin(dp[1], dp[0] + 5)
  ## doAssert dp == @[0, 5]
  ## ```
  mixin `<`
  if value < target:
    target = value
    result = true

proc chmax*[T](target: var T; value: T): bool {.discardable, inline.} =
  ## `target` を、`value` の方が大きければ `value` に置き換え、置き換えたかを返す。
  ##
  ## 等しいときや、`NaN` のように比較できないときは変えずに `false` を返す。比較は 1 回だけ行う。
  ##
  ## 戻り値は使わなくてもよい。`target` の式を `value` より先に評価する（Rust 版のマクロとは逆）。`value` の式の中で、`target` を含む `seq` の長さを変えてはならない。
  ##
  ## ```nim
  ## var dp = @[0, -100]
  ## chmax(dp[1], dp[0] + 5)
  ## doAssert dp == @[0, 5]
  ## ```
  mixin `<`
  if target < value:
    target = value
    result = true
