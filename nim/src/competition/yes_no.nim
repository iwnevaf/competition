proc yesNo*(value: bool): string =
  ## `true` なら `"Yes"`、`false` なら `"No"` を返す。
  if value: "Yes" else: "No"
