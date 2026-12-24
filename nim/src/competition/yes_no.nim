proc yesNo*(value: bool): string =
  ## `true` なら `"Yes"`、`false` なら `"No"` を返す。`O(1)`。
  ##
  ## ```nim
  ## doAssert (1 < 2).yesNo == "Yes"
  ## ```
  if value: "Yes" else: "No"
