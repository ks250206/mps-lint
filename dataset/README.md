# VMP-300 用の合成 MPS データセット

[linked.mps](vmp300/linked.mps) は下表の12手法を順に実行する設定です。13番目の Loop は手法12の MB に1回戻ります。同じパラメーターを手法ごとに保存した単独ファイルで、連結時の問題と手法内の問題を切り分けられます。数値は設定の読み込み試験用に選んだものです。

| 順番 | 単独ファイル | 検証する設定 |
| --- | --- | --- |
| 1 | [OCV](vmp300/ocv.mps) | 5分休止、1秒ごとに記録 |
| 2 | [CA](vmp300/ca.mps) | 開回路電位に対して +25 mV を20秒保持 |
| 3 | [CP](vmp300/cp.mps) | +0.050 mA を最長30秒、電圧上限 3.500 V |
| 4 | [CV](vmp300/cv.mps) | 開回路電位基準で +50 mV と −50 mV の折り返し、2 mV/s |
| 5 | [LSV](vmp300/lsv.mps) | 5秒休止後、開回路電位から +80 mV まで 2 mV/s で掃引 |
| 6 | [PEIS](vmp300/peis.mps) | 電圧振幅 10 mV、100 kHz → 1 Hz |
| 7 | [GEIS](vmp300/geis.mps) | 電流振幅 0.010 mA、10 kHz → 2 Hz |
| 8 | [BCD](vmp300/bcd.mps) | +0.200 mA で充電、−0.200 mA で放電。各段の時間上限は1時間 |
| 9 | [GCPL](vmp300/gcpl.mps) | Ns 0 は休止、Ns 1 は +0.100 mA、最長10分、電圧上限 3.550 V |
| 10 | [Modular Galvano](vmp300/mg.mps) | 休止 → +0.050 mA 保持 → +0.100 mA まで電流掃引 |
| 11 | [Modular Potentio](vmp300/mp.mps) | 休止 → 開回路電位基準で +25 mV 保持 → 0 から +50 mV まで電位掃引 |
| 12 | [Modulo Bat](vmp300/mb.mps) | CC-CV 充電（0.200 mA、3.600 V、終止電流 0.020 mA）、時間上限 1 h、記録間隔 1 s。その後 PEIS |

## 検証

2026年12月8日、Windows 版 EC-Lab 11.62.9 の仮想 VMP-300 で、12件の単独ファイルと連結ファイルをそれぞれ OLE-COM の `IEClabExe.LoadSettings` に渡しました。13件とも戻り値は `1` でした。連結ファイルを EC-Lab の **Save Settings As** で再保存し、13の手法名、342行のラベルと順序、568個のパラメーター値を照合しました。数値と時間の表記差を正規化すると全件一致しました。検証範囲はオフラインでの設定読み込みと再保存です。

リポジトリのルートで以下を実行すると、全ファイルを再検査できます。`lake test` では、単独手法と連結版の各行・各列の一致、Loop の戻り先と回数も照合します。

```sh
lake build
.lake/build/bin/mps-lint -- dataset/vmp300/*.mps
lake test
```

## 1セル変異による EC-Lab との比較

連結ファイルの1セルだけを変えた9例を、仮想 VMP-300 の EC-Lab 11.62.9 で確認しました。各例で `LoadSettings` は `1` を返しました。その後の **Accept** による設定確定と、**Save Settings As** で再保存した値を判定基準とします。BCD と MB の2例は確定時に拒否されました。測定は開始していません。

| 手法・設定 | 1セルの変更 | EC-Lab 11.62.9 の観測 | 現行 linter の期待結果 |
| --- | --- | --- | --- |
| OCV・休止時間 | 5分 → 6分30秒 | 確定し、6分30秒を保持 | 通過 |
| Loop・手法の飛び先 | `12` → `+12` | 確定し、`12` として保存 | 通過 |
| GCPL・休止段 Ns 0 の `dt1 (s)` | 0 → 1 | 確定し、この値を 0 秒に戻す | 警告 `GCPL-REST-INTERVAL` |
| BCD・第2電流 | −0.200 → +0.200 mA | 両段が充電になるため確定を拒否 | エラー `BCD-DIRECTION` |
| MB・CC-CV の Time 上限 | 1 → 0 h | 正の時間上限が必要なため確定を拒否 | エラー `MPS-QUANTITY` |
| MB・CC-CV の有効な Time 上限の単位（Ns 0） | `h` → `mA` | 確定し、1 s として保存 | 警告 `MB-TIME-UNIT` |
| MB・PEIS の開始周波数の単位（Ns 1） | `kHz` → `mA` | 確定し、100 Hz として保存 | 警告 `MB-PEIS-FREQ-UNIT` |
| PEIS・Single sine の振幅 `Va (mV)` | `10.000` → `abc` | 確定。画面は 0.1 mV、保存値は 0.0 mV | 警告 `PEIS-AMPLITUDE` |
| MB・無効な Time 上限の単位（Ns 1、`lim_nb = 0`） | `h` → `mA` | 保存欄は `s` に戻る。有効な制限は0件のまま | 通過 |

初回の linter は Loop の `+12` を拒否し、GCPL の記録間隔と新たに検証した3つの有効欄の補正を見逃していました。MB を編集・確定した3例では、変更対象以外にも使用していない制御欄の書き換えを観測しました。表の判定は変更した欄と設定上の役割に対応します。

上表はネイティブで確認した範囲も示しています。MB の Time 制限では同じ単位を有効・無効の両方に入れています。周波数の単位補正を再保存まで確認したのは開始周波数です。終了周波数は画面で同じ5つの単位候補を確認し、Lean のテストで検査しています。Single sine 振幅の数値の上下限、他の励起モード、異なるハードウェアでの挙動は、この9例では未検証です。

以下のコマンドは指定した新規ディレクトリに9件を生成します。`compare` は、この合成データセットの入力と EC-Lab で再保存した全手法・全パラメーター行を照合します。数値・時間の同値な表記を許容し、差分があれば終了コード `1` を返します。

```sh
python3 dataset/mutation_pilot.py generate /tmp/mps-pilot
.lake/build/bin/mps-lint -- /tmp/mps-pilot/*.mps
python3 dataset/mutation_pilot.py compare /tmp/mps-pilot/02-loop-plus.mps /path/to/resaved-loop.mps
```

EC-Lab を起動せずに今回の観測結果と現在の linter を再比較するには、次のコマンドを使います。`accept` は設定確定の可否と拒否理由を、`preserve` はさらに値の自動補正に対する警告を採点します。有効数の外にある MB 制限スロットは警告対象外です。採点では終了コード、診断の重大度とコード、手法内の対象行・列を照合します。食い違いがあれば終了コード `1` を返します。

```sh
python3 dataset/mutation_pilot.py score .lake/build/bin/mps-lint --criterion accept
python3 dataset/mutation_pilot.py score .lake/build/bin/mps-lint --criterion preserve
```

## 変異の目録・ラベル・採点

上の9例は人が選び、規則の修正にも使ったため、その一致率は未知の設定に対する性能を表しません。[mutants.py](mutants.py) は、連結ファイルの全セルに対する1セル変異を目録にします。その中から層別に抽出した変異に EC-Lab の結果をラベルとして付け、偽陽性・偽陰性を推定します。

| ファイル | 内容 |
| --- | --- |
| [catalog/vmp300-linked.jsonl](catalog/vmp300-linked.jsonl) | 568セルに対する2660変異。各変異に、作成時の linter の判定（エラー・警告・通過）を保存する。この判定は抽出の層の定義なので、ラベルを付け始めた後は作り直さない |
| [labels/ec-lab-11.62.9-vmp300.jsonl](labels/ec-lab-11.62.9-vmp300.jsonl) | EC-Lab の観測結果。上の9例を `split: dev` として収録 |

どのセルにも空欄と `abc` を入れます。それ以外の変異は元の値の種類で決まります。数値なら `0`、符号反転、`99999`、`+` 付き、小数点のコンマ化です。時間なら `0:00:00.000`、`0:60:00.000`、`999:00:00.000`、単位なら同じ次元の別単位と別次元の単位を使います。その他の値は、同じ行名で使われている別の値と入れ替えます。変異の ID は、元ファイル、手法番号、行番号、列、新しい値から決まります。ID のハッシュで約30%を保留用（holdout）に割り当て、残りを開発用（dev）とします。

ラベルは EC-Lab の結果を4値で記録します。

| 値 | 意味 |
| --- | --- |
| `rejected` | Accept で確定できない |
| `corrected` | 確定はできるが、再保存した値が入力と違う（数値・時間の同値な表記は同じとみなす） |
| `preserved` | 確定でき、値も変わらない |
| `inactive` | 値は変わるが、有効な設定では使われない欄（判定は記録者が `--inactive` で指定） |

linter の判定はエラー・警告・通過の3値です。`COVERAGE-*` の警告は「未検査」の通知なので通過として扱います。2つの基準で陽性を定義します。

| 基準 | EC-Lab 側の陽性 | linter 側の陽性 |
| --- | --- | --- |
| `accept` | `rejected` | エラー |
| `preserve` | `rejected`・`corrected` | エラー・警告 |

### 手順

```sh
lake build
# 未ラベルの変異を層別に抽出する（層は凍結した判定 × 手法番号）
python3 dataset/mutants.py sample dataset/catalog/vmp300-linked.jsonl batch.jsonl -n 60 \
  --labels dataset/labels/ec-lab-11.62.9-vmp300.jsonl
python3 dataset/mutants.py materialize batch.jsonl mutants/
```

`mutants/` の各ファイルを EC-Lab で読み込み、Accept で確定し、Save Settings As で再保存します。OLE COM の `LoadSettings` は確定時に拒否される設定でも `1` を返しました。また、OLE COM には設定を保存する関数がありません。そのため、確定と再保存は画面で行います。`RunChannel` は測定を開始し、OLECOM モード中は確認画面に自動で YES と答えるので、検証では呼びません。結果は1件ずつ記録します。

```sh
python3 dataset/mutants.py record batch.jsonl <id> accepted --resaved resaved/<id>.mps \
  --labels dataset/labels/ec-lab-11.62.9-vmp300.jsonl \
  --software "EC-Lab 11.62.9" --device "VMP-300 (virtual)" --observed 2026-12-08
python3 dataset/mutants.py record batch.jsonl <id> rejected --labels ... --software ... --device ... --observed ...
```

`record` は対象セルの保存値を読み、`preserved` と `corrected` を判定します。対象以外で変わったセルは `side_effects` に残します。

```sh
python3 dataset/mutants.py score dataset/labels/ec-lab-11.62.9-vmp300.jsonl \
  --linter .lake/build/bin/mps-lint --catalog dataset/catalog/vmp300-linked.jsonl
python3 -m unittest discover dataset
```

`score` は、ラベル付きの変異を現在の linter で検査し直します。holdout と dev それぞれについて、linter（3値）× EC-Lab（4値）の表と、基準ごとの TP・FP・FN・TN、適合率・再現率・特異度（Wilson 95% 区間）を表示します。holdout では、抽出した層の母数で重み付けした目録全体の推定値も、層内ブートストラップの 95% 区間付きで示します。ラベルのない層は推定の対象外となり、その割合も表示します。dev の不一致は一覧にして終了コード `1` を返します。holdout の個別事例は、規則づくりに使わないよう `--show-holdout` を付けたときだけ表示します。元ファイルが変わった場合は、ラベル時の SHA-256 と一致しないため採点を止めます。
