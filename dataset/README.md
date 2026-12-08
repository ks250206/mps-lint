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

連結ファイルを基準に、毎回1セルだけ変更しました。仮想 VMP-300 の EC-Lab 11.62.9 で、読み込み後に **Accept** で設定を確定できるかを確認し、再保存した手法・行・値を入力と照合しました。5件すべてで `LoadSettings` の戻り値は `1` でした。BCD と MB は確定時にエラーが出たため、読み込みの戻り値や下書きの保存だけでは判別できません。

| 変更 | EC-Lab 11.62.9 の観測 | linter の結果 | 判定 |
| --- | --- | --- | --- |
| OCV の休止を 5分 → 6分30秒 | 確定。6分30秒を保持 | 通過 | 一致 |
| Loop の飛び先を `12` → `+12` | 確定。手法12に戻り、再保存値は `12` | `MPS-INTEGER` | 偽陽性 |
| GCPL の休止段（Ns 0）の `dt1 (s)` を 0 → 1 | 確定。再保存時にはこの値だけが 0 秒に戻った | 通過 | 値の自動補正の見逃し |
| BCD の第2電流を −0.200 → +0.200 mA | 確定を拒否。2回とも充電になる旨を表示 | `BCD-DIRECTION` | 一致 |
| MB の CC-CV の時間上限を 1 → 0 h | 確定を拒否。時間上限には正の値が必要と表示 | `MPS-QUANTITY` | 一致 |

GCPL の分類は判定基準に依存します。「設定を確定できるか」なら EC-Lab と linter は一致し、「指定したパラメーター値を保持できるか」まで含めると偽陰性です。検証したのはこの5例の設定確定と再保存までで、測定は開始していません。

以下のコマンドは指定した新規ディレクトリに5件を生成します。`compare` は、この合成データセットの入力と EC-Lab で再保存したファイルの手法・パラメーター行を照合します。数値・時間の同値な表記を許容し、差分があれば終了コード `1` を返します。

```sh
python3 dataset/mutation_pilot.py generate /tmp/mps-pilot
.lake/build/bin/mps-lint -- /tmp/mps-pilot/*.mps
python3 dataset/mutation_pilot.py compare /tmp/mps-pilot/02-loop-plus.mps /path/to/resaved-loop.mps
```

EC-Lab を起動せずに今回の観測結果と現在の linter を再比較するには、次のコマンドを使います。`accept` は設定確定の可否、`preserve` は確定と値の保持を採点します。各変異の偽陽性・偽陰性を表示し、食い違いがあれば終了コード `1` を返します。

```sh
python3 dataset/mutation_pilot.py score .lake/build/bin/mps-lint --criterion accept
python3 dataset/mutation_pilot.py score .lake/build/bin/mps-lint --criterion preserve
```
