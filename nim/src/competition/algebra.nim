template zero*[T: SomeNumber](t: typedesc[T]): T =
  ## 加法の単位元。独自の型では `zero(T)` を多重定義する。
  T(0)

template one*[T: SomeNumber](t: typedesc[T]): T =
  ## 乗法の単位元。独自の型では `one(T)` を多重定義する。
  T(1)
