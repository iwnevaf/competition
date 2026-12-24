# Nim 版ライブラリ

Rust 版とほぼ同じ名前・インターフェースの Nim 版を `nim/` に置く。既存のモジュールは Rust 版から移植した。今後のモジュールは、最初から両方の言語で実装する。移植では Rust 版のライブラリを変更しなかった（`cpt` は Nim に対応させた）。

- [規約](conventions.md): 命名、型の対応、呼び出し方、エラー、コンパイル条件
- [遅延イテレータ](../modules/lazy-iterator/README.md): 使い方
- [SortedTable・SortedSet](../modules/sorted-table/README.md): 標準にない、キーの昇順に並ぶ表と集合
- [解答と提出](../tools/nim-submission.md): `cpt` の Nim 対応と単一ファイルへの展開

## 目的

- 所有権と借用に悩まされず、Rust のイテレータと同じ感覚で関数型指向のコードを書けるようにする。
- Rust 版で決めた契約（境界条件、同値な答えの選び方、計算量）を引き継ぎ、どちらの言語でも同じ考え方で解答を書けるようにする。

## 契約の置き場所

契約は、両方の言語に共通の[モジュールの文書](../README.md)で定める。どちらの言語についても同じ文書に書き、Nim 版に固有の実装方法と計測は、各モジュールの `internals.md` の「Nim での対応」と「検証の方法と結果」に書く。

## 移植の経過

既存のモジュールは、次の 3 段階で移植した。

| 段階 | 内容 | 進め方 |
|---|---|---|
| 1（#148） | 文書の整備と細かい仕様の決定 | 単独の Issue・PR |
| 2（#149） | 遅延イテレータの実装と検証 | 単独の Issue・PR。段階 1 のマージ後に始める |
| 3（#150） | 残りのモジュールの移植と `cpt` の Nim 対応 | 1 つのセッションでまとめて進める。段階 2 のマージ後に始める |

段階 3 ではモジュールごとの Issue・仕様 PR を作らず、1 つの Issue・PR の中でモジュールごとにコミットを分けた。仕様が未決のモジュール（多倍長整数、偏角ソートなど）は移植の対象に含めていない。

## 検証条件

全モジュールに共通の条件を示す。モジュールごとの条件は、各モジュールの `internals.md` にある。

- Rust 版の `tests/` の固定ケース・乱択・愚直解・性能テストを、Nim 版でも行う。`usize` の境界のように Nim で意味を持たないケースは除く。
- `examples/` の提出例を Nim でも書き、`tests/problems/` のサンプルを共用して出力を比べる。サンプルのファイルは複製しない。次は除くか、書き換える。

  | 提出例 | 扱い |
  |---|---|
  | [`library_checker_many_aplusb_128bit`](../examples/library_checker_many_aplusb_128bit.md) | 除く。128 ビット整数の入出力は対象外 |
  | [`library_checker_static_range_sum_unsigned`](../examples/library_checker_static_range_sum.md) | 除く。`from_unsigned` を移植しないため |
  | [`display_line_types`](../examples/display_line_types.md) | 除く。`DisplayLine` を移植しないため |
  | [`scanner_signed_sum`](../examples/scanner_signed_sum.md) | 総和が 64 ビットを超えるサンプル（`over_i64`・`under_i64`）だけを除く |
  | [`library_checker_kth_root_integer`](../examples/library_checker_kth_root_integer.md) | 128 ビットの代わりに `lastTrue(0'u64 .. a, …)` を使い、冪の比較は除算でオーバーフローを避ける |

- Library Checker の提出例は公式ケースで検証する。
- 乱択の一部では、Rust 版と Nim 版の提出例に同じ入力を与え、出力が一致することを確かめる。
- 独自のモノイドを解答側で定義しても `segmentTree`・`binaryPow` などで使える。
- 性能: Rust 版の性能テストと同じ入力で、制限時間内に終わる。Rust 版の 2 倍を超えて遅いものは原因を調べ、結果を記録する。

## 配置

```text
nim/
  src/
    competition.nim          全モジュールを再公開する入口
    competition/<module>.nim 各モジュール（Rust の src/<module>.rs に対応）
  tests/                     テスト（`run.nim` でまとめて実行する）
  examples/                  提出例
```

解答は `import competition` だけで全モジュールを使える。
