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

同じ日に、同じ13件を EC-Lab 11.72.4 の仮想 VMP-300 と仮想 VMP3 にも読み込みました。どちらでも13件とも確定されました。11.72.4 で再保存した連結ファイルは、バージョン行（`v11.72`）とファイルパスを除いて 11.62.9 の再保存と同一でした。仮想 VMP3 の再保存も手法部分は同一で、ヘッダーだけが違いました（`Device : VMP3`、`CE vs. WE compliance from -10 V to 10 V` の行が加わり、`Ewe,I filtering`・`Channel : Floating`・`Cable` の行がない）。

リポジトリのルートで以下を実行すると、全ファイルを再検査できます。`lake test` では、単独手法と連結版の各行・各列の一致、Loop の戻り先と回数も照合します。

```sh
lake build
.lake/build/bin/mps-lint -- dataset/vmp300/*.mps
lake test
```

## 1セル変異による EC-Lab との比較

連結ファイルの1セルだけを変えた9例を、仮想 VMP-300 の EC-Lab 11.62.9 で確認しました。各例で `LoadSettings` は `1` を返しました。その後の **Accept** による設定確定と、**Save Settings As** で再保存した値を判定基準とします。BCD と MB の2例は確定時に拒否されました。測定は開始していません。後に同じ2例を [ec_lab_native.py](ec_lab_native.py) で読み込み直したところ、`LoadSettings` の直後に Messages 欄へ拒否理由（`Can not perform two charges with this technique !` と `Time limit cannot be negative or null !`）が記録され、チャンネルは Modify mode のままでした。`LoadSettings` は読み込みと確定を続けて行い、戻り値 `1` は確定の成否を表しません。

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
| [catalog/vmp300-linked.jsonl](catalog/vmp300-linked.jsonl) | 568セルに対する2660変異。各変異に、作成時の linter の判定（エラー・警告・通過）と元ファイルの SHA-256 を保存する。この判定は抽出の層の定義なので、ラベルを付け始めた後は作り直さない |
| [labels/ec-lab-11.62.9-vmp300.jsonl](labels/ec-lab-11.62.9-vmp300.jsonl) | EC-Lab の観測結果。上の9例（`split: dev`）、層別抽出した12例（batch1）、holdout から無作為抽出した60例（batch2） |
| [labels/ec-lab-11.72.4-vmp300.jsonl](labels/ec-lab-11.72.4-vmp300.jsonl) | 上の81例を EC-Lab 11.72.4 の仮想 VMP-300 で確認し直した結果 |
| [labels/ec-lab-11.72.4-vmp3.jsonl](labels/ec-lab-11.72.4-vmp3.jsonl) | 同じ81例（VMP-300 の元ファイルの変異）を 11.72.4 の仮想 VMP3 のチャンネルに読み込んだ結果。`score` は元ファイルのヘッダーどおり VMP-300 として検査するので、VMP3 の規則の評価には使えない |
| [labels/ec-lab-11.62.9-vmp3.jsonl](labels/ec-lab-11.62.9-vmp3.jsonl) | 同じ81例を 11.62.9 の仮想 VMP3 のチャンネルに読み込んだ結果。11.72.4 の VMP3 と81例すべて一致 |
| [ec-lab-11.50/vmp300-linked.mps](ec-lab-11.50/vmp300-linked.mps)・[ec-lab-11.50/vmp3-linked.mps](ec-lab-11.50/vmp3-linked.mps) | EC-Lab 11.50 用の元ファイル。[vmp300/linked.mps](vmp300/linked.mps) から MB の `lim1_Qprev_pct` 行を除き、バージョン行を `v11.50`、`Device` をそれぞれの機種にしたもの |
| [labels/ec-lab-11.50-vmp300.jsonl](labels/ec-lab-11.50-vmp300.jsonl) | 81例を 11.50 の VMP-300 用の元ファイルに移し（`port`）、11.50 の仮想 VMP-300 で読み込んだ結果 |
| [labels/ec-lab-11.50-vmp3.jsonl](labels/ec-lab-11.50-vmp3.jsonl) | 81例を 11.50 の VMP3 用の元ファイルに移し、11.50 の仮想 VMP3 で読み込んだ結果。ヘッダーが VMP3 なので、`score` で VMP3 の規則も評価できる |
| [ec_lab_native.py](ec_lab_native.py) | Windows で EC-Lab に変異を読み込ませ、確定の成否と再保存ファイルを集める |

どのセルにも空欄と `abc` を入れます。それ以外の変異は元の値の種類で決まります。数値なら `0`、符号反転、`99999`、`+` 付き、小数点のコンマ化です。時間なら `0:00:00.000`、`0:60:00.000`、`999:00:00.000`、単位なら同じ次元の別単位と別次元の単位を使います。その他の値は、同じ行名で使われている別の値と入れ替えます。変異の ID は、元ファイル、手法番号、行番号、列、新しい値から決まります。ID のハッシュで約30%を保留用（holdout）に割り当て、残りを開発用（dev）とします。

ラベルは EC-Lab の結果を4値で記録します。

| 値 | 意味 |
| --- | --- |
| `rejected` | EC-Lab が確定しない。Messages 欄にエラーが記録され、チャンネルが Modify mode のまま残る |
| `corrected` | 確定はできるが、再保存した値が入力と違う（数値・時間の同値な表記と、単位の接頭辞 `µ`・`u` は同じとみなす。EC-Lab は `µA` を `uA` と保存する） |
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
python3 dataset/mutants.py sample dataset/catalog/vmp300-linked.jsonl batch.jsonl -n 60 --split holdout \
  --labels dataset/labels/ec-lab-11.62.9-vmp300.jsonl
python3 dataset/mutants.py materialize batch.jsonl mutants/
```

`sample` は各層に最低1件を割り当て、残りを層の大きさに比例して配分し、層の中では単純無作為に引きます。`--split` を付けると、その分割の変異だけから引きます。`materialize` と `record` は、目録に保存した SHA-256 と手元の元ファイルを照合し、違えば止まります。

`mutants/` を Windows にコピーし、EC-Lab を OLE-COM モードで起動した状態で、`comtypes` を入れた Python から実行します。`--channel` は EC-Lab の画面に表示されるチャンネル番号です。

```powershell
python dataset\ec_lab_native.py mutants out --channel 12 --restore dataset\vmp300\linked.mps
```

各変異を OLE COM の `LoadSettings` でチャンネルに読み込みます。`LoadSettings` は読み込みと確定を続けて行い、拒否した設定にも `1` を返します。そこでスクリプトは EC-Lab の画面表示で判定します。Messages 欄に新しい行が増え、ステータスバーが赤い **Modify mode** のままなら `rejected` です。**Read mode** に戻れば確定済みです。この場合は **Experiment → Save Settings As** の画面を操作して `out/r-<id>.mps` に再保存します。OLE COM には設定を保存する関数がないためです。Messages 欄の新しい行は `out/results.jsonl` に残します。11.72 は既定で Messages 欄を表示しません。**View → Messages** で表示すると行を読みます。表示しない場合 `messages` は `null` になり、判定はモード表示だけで行います。モード表示は、ステータスバーの鍵アイコンの直後にある表示中のパネルです。VMP3 のステータスバーには非表示のパネル（`Floating`・`Cable` など）が重なって残っているため、表示中のパネルだけを見ます。読み込みのたびに、ステータスバーのチャンネル番号が `--channel` と一致することも確かめます。OLECOM モードの EC-Lab は確認の問い（例: `Force dt1 (s) to 0 and continue ?`）に自動で YES と答えます。こうした補正は再保存値の違いとして `corrected` になります。最後に `--restore` のファイルを読み込み直します。

スクリプトは測定を開始しません。`RunChannel` は呼ばず、送るメニュー命令は Save Settings As だけです。`RunChannel` は測定を開始し、OLECOM モード中は確認画面にも自動で YES と答えます。OLE COM の `MeasureStatus` で、チャンネルが未接続か停止中であることを各変異の前に確かめます。それ以外の状態なら止まります。

結果をラベルに取り込みます。ラベル済みの変異は飛ばすため、同じ結果を何度取り込んでも重複しません。

```sh
python3 dataset/mutants.py ingest batch.jsonl out --labels dataset/labels/ec-lab-11.62.9-vmp300.jsonl \
  --software "EC-Lab 11.62.9" --device "VMP-300 (virtual)" --observed 2026-12-08
```

画面で操作した場合は1件ずつ記録できます。`--message` には EC-Lab の表示を書きます（複数回指定可）。

```sh
python3 dataset/mutants.py record batch.jsonl <id> accepted --resaved resaved/<id>.mps \
  --labels dataset/labels/ec-lab-11.62.9-vmp300.jsonl \
  --software "EC-Lab 11.62.9" --device "VMP-300 (virtual)" --observed 2026-12-08
python3 dataset/mutants.py record batch.jsonl <id> rejected --message "..." --labels ... --software ... --device ... --observed ...
```

`record` は対象セルの保存値を読み、`preserved` と `corrected` を判定します。対象以外で変わったセルは `side_effects` に残します。

```sh
python3 dataset/mutants.py score dataset/labels/ec-lab-11.62.9-vmp300.jsonl \
  --linter .lake/build/bin/mps-lint --catalog dataset/catalog/vmp300-linked.jsonl
python3 -m unittest discover dataset
```

`score` は、ラベル付きの変異を現在の linter で検査し直します。holdout と dev それぞれについて、linter（3値）× EC-Lab（4値）の表と、基準ごとの TP・FP・FN・TN、適合率・再現率・特異度（Wilson 95% 区間）を表示します。holdout では目録全体の推定値も、層内ブートストラップの 95% 区間付きで示します。`sample` が引いた変異は、それぞれ層の母数 N_s を抽出数 n_s で割った件数を代表します。それ以外の方法で選んだラベルは自分自身だけを表し、その分を N_s から除きます。dev に固定したラベル（人が選んだ例）の変異は、holdout の母数から除きます。無作為抽出のない層は推定の対象外となり、推定が覆う割合も表示します。抽出が1件だけの層は単独ではばらつかないので、区間の計算では判定（エラー・警告・通過）ごとにまとめて再標本化します。dev の不一致は一覧にして終了コード `1` を返します。holdout の個別事例は、規則づくりに使わないよう `--show-holdout` を付けたときだけ表示します。元ファイルが目録の作成時から変わった場合は、SHA-256 が一致しないため採点を止めます。

### batch1（2026年12月8日）

目録から未ラベルの変異を12件、層別に抽出しました（`sample -n 12 --seed 1`）。仮想 VMP-300 のチャンネル12で `ec_lab_native.py` を使って確認しています。12件とも確定され、拒否はありませんでした。10件が dev、2件が holdout です。batch1 は層内で演算子を交互に選ぶ旧方式で抽出したため、無作為抽出には当たりません。目録全体の推定では、各ラベルは自分自身だけを表します。dev の10件の内訳は次のとおりです。

- 5件は値を保持しました。`µA` への単位変更3件は `uA` として保存され、Modular Galvano の `0:60:00.000` は `1:00:0.0000` として保存されました。
- 5件は値が変わりました（`corrected`）。Modular Galvano と Modulo Bat の `Bandwidth` を変えた2件では、`ERROR : All bandwidth values must be the same !` という確認が出て、OLECOM モードの自動応答で元の値に戻りました。残る3件は空欄または `abc` を入れた変異で、既定値か元の値に置き換わりました。

同じ12件を2回読み込むと、2回とも判定と保存値が一致しました。パイロットで拒否された BCD と MB の2例は、このスクリプトでも `rejected` になりました。

現在の linter で dev の19件を採点すると、`accept` 基準は TP 2・FP 2・FN 0・TN 15、`preserve` 基準は TP 8・FP 0・FN 3・TN 8 です。`accept` の FP 2件は、Modular Galvano の `Bandwidth` を `99999` にした変異と、Modular Potentio の `Mode` を空欄にした変異です。どちらも linter はエラーですが、EC-Lab は値を補正して確定しました。前者は確認を出して元の値に戻し、後者は `0` を保存しました。`preserve` の FN 3件は、Modulo Bat の `Bandwidth` を `abc`、CV の `vs.` を空欄、LSV の `step percent` を `abc` にした変異です。EC-Lab は値を置き換えましたが、linter は通過させました。holdout のラベルはまだ2件しかなく、目録全体の推定には足りません。

### batch2（2026年12月8日、holdout から60件）

目録全体の推定のため、holdout だけから60件を層別に無作為抽出しました（`sample -n 60 --split holdout --seed 2`）。26層にわたり、そのうち14層は抽出が1件です。確認方法は batch1 と同じで、本番の前後にパイロットの却下例2件で判定が働くことを確かめています。EC-Lab の結果は、拒否6件、補正28件、保持26件でした。

holdout のラベル62件（batch1 の2件を含む）を現在の linter で採点した表です。個別の事例は、規則づくりに使わないよう見ていません。

| linter \ EC-Lab | rejected | corrected | preserved |
| --- | --- | --- | --- |
| エラー | 3 | 7 | 5 |
| 警告 | 0 | 1 | 0 |
| 通過 | 3 | 21 | 22 |

これを層の母数で重み付けした、holdout 757件全体の推定値です（括弧は層内ブートストラップ 2000回の 95% 区間）。

| 基準 | 適合率 | 再現率 | 特異度 |
| --- | --- | --- | --- |
| `accept` | 0.14 [0.00, 0.32] | 0.23 [0.00, 0.70] | 0.86 [0.81, 0.90] |
| `preserve` | 0.62 [0.35, 0.95] | 0.17 [0.11, 0.24] | 0.88 [0.75, 0.99] |

EC-Lab が拒否するか値を変える変異のうち、linter が警告以上を出すのは推定で約6件に1件です（`preserve` の再現率 0.17）。linter のエラーのうち EC-Lab も拒否するものは推定14%にとどまります（`accept` の適合率）。警告以上を出した変異に広げると、EC-Lab が拒否または補正するものは推定62%で、残りは EC-Lab が値を変えずに確定する誤警報です（`preserve` の適合率）。

`inactive` は自動では判定しません。そのため `corrected` には、有効な設定で使われない欄の変化も含まれている可能性があります。拒否は6件しかないため、`accept` の再現率の区間は広くなっています。

### EC-Lab 11.72.4 での再確認（2026年12月8日）

ラベル付きの81例（パイロット9例、batch1、batch2）を、EC-Lab 11.72.4 の仮想 VMP-300 で `ec_lab_native.py` を使って読み込み直しました。確定の成否、保存値、対象以外で変わったセルは81例すべてで 11.62.9 と一致しました。違いは記録上の2点だけです。パイロットの OCV の例は、11.62.9 のラベルでは手入力の `0:06:30.000`、11.72.4 では保存ファイルどおりの `0:06:30.0000` です（11.62.9 の再保存も `0:06:30.0000`）。無効な Time 上限の例は、どちらも `--inactive` で記録しました。この一致から、linter は 11.72 にも 11.62 の行順と補正の警告を適用します。採点結果は 11.62.9 のラベルと同じです。

```sh
python3 dataset/mutants.py materialize dataset/labels/ec-lab-11.62.9-vmp300.jsonl all81/
python3 dataset/mutants.py ingest dataset/labels/ec-lab-11.62.9-vmp300.jsonl out \
  --labels dataset/labels/ec-lab-11.72.4-vmp300.jsonl \
  --software "EC-Lab 11.72.4" --device "VMP-300 (virtual)" --observed 2026-12-08
```

`record` と `ingest` は、元のラベルの `split: dev` を引き継ぎます。

同じ81例を仮想 VMP3 で読み込むと、dev の19例はすべて VMP-300 と同じ結果でした。holdout の62例では61例が一致し、1例が違いました。この1例は規則づくりに使わないよう、内容を見ていません。

### EC-Lab 11.62.9 の VMP3 と EC-Lab 11.50（2026年12月8日）

同じ81例を、EC-Lab 11.62.9 の仮想 VMP3 で読み込みました。81例すべてで、確定の成否と保存値が 11.72.4 の VMP3 と一致しました。11.62 と 11.72 は、ヘッダーの `Device` がチャンネルの機種と違うファイルも読み込みます。

EC-Lab 11.50 は、11.62・11.72 と次の点で違いました。

- ヘッダーの `Device` がチャンネルの機種と違うファイルは読み込みません。`LoadSettings` が `0` を返し、チャンネルの設定は変わりません。`ec_lab_native.py` はこの結果を `not_loaded` とし、`ingest` は取り込みません。
- 11.62 形式の MB 制限スロット（`lim1_Qprev_pct` 行）を含むファイルは、読み込みますが確定を拒否します。linter はこのファイルに `MB-LAYOUT` を出します。バージョン行は影響しません。11.50 形式の行のまま `v11.62` と書いたファイルは確定されました。
- 時間を `0:05:0.0000` のように保存します。採点では同値な表記として扱います。
- スクリプトは Messages 欄の行を読めませんでした。確定の成否はステータスバーのモード表示で判定しています。

そこで、11.62 の元ファイルから 11.50 用の元ファイルを機種ごとに作り、ラベル付きの変異を `port` で移しました。

```sh
python3 dataset/mutants.py port dataset/labels/ec-lab-11.62.9-vmp300.jsonl \
  dataset/ec-lab-11.50/vmp300-linked.mps port-1150-vmp300.jsonl
python3 dataset/mutants.py materialize port-1150-vmp300.jsonl p1150v300/
```

`port` は、移し先の元ファイルで同じ手法番号・行名・列のセルを探します。同じ行名が1つの手法に複数ある場合（CV の `vs.`）は、出現順で対応させます。移し先にない行（`lim1_Qprev_pct`）の変異は飛ばします。元の値が一致しない場合は止まります。移した変異には新しい ID と移し先の SHA-256 が付き、元のラベルの `split` を引き継ぎ、`ported_from` に元の ID を残します。今回の81例には飛ばす変異がありませんでした。

11.50 の仮想 VMP-300 では、81例すべてで確定の成否と保存値が 11.62.9 の VMP-300 と一致しました。11.50 の仮想 VMP3 では、81例すべてが 11.72.4 の VMP3 と一致しました。VMP3 と VMP-300 で結果が違う holdout の1例は、3つの版で同じでした。無効な Time 上限のパイロット例は、どちらも `--inactive` で記録しています。

この一致から、linter は 11.50 のファイルにも 11.62 と同じ補正の警告と Loop の `+12` の扱いを適用します。11.50 の VMP-300 のラベルの採点結果は、11.62.9 のラベルと同じです。11.50 の VMP3 のラベルは VMP3 のヘッダーで検査されます。holdout の `preserve` 基準は TP 12・FP 4・FN 24・TN 22 で、VMP-300 のラベルより TP が1件多くなりました。目録は 11.62 の元ファイルから作ったため、移したラベルは目録全体の推定には使いません（`--catalog` を付けても対象外になります）。

データセットの13件は、11.62.9 の仮想 VMP3 で13件とも確定されました。11.50 の仮想 VMP3 では、MB の `lim1_Qprev_pct` 行を除き、バージョン行と `Device` を書き換えた13件が確定されました。11.50 の VMP-300 では、この13件を確かめていません。VMP3 で [mb](vmp300/mb.mps) を再保存すると、11.50・11.62.9 とも `ctrl_TO_t_unit` が `s` から `d` になり、2列目の `ctrl4_val`・`ctrl5_val` が空欄になりました。この MB のタイムアウトは 0 なので、設定は変わりません。

## 機種別の上限（VMP3・VMP-300）

EC-Lab 11.72.4・11.62.9・11.50 の仮想 VMP-300 と仮想 VMP3 に、[peis](vmp300/peis.mps)・[geis](vmp300/geis.mps)・[mb](vmp300/mb.mps)・[cp](vmp300/cp.mps) の1セルを変えた手作りの例を読み込みました。11.50 では、11.50 用に書き換えた同じ例を使いました。拒否と書いた例のほかはすべて確定され、測定は開始していません。結果は3つの版で同じでした。違いは VMP-300 の EIS の上限だけです。確認や通知の文面は 11.72.4 と 11.62.9 のものです。11.50 では Messages 欄の行を読めませんでした。

| 変更 | 仮想 VMP-300 | 仮想 VMP3 |
| --- | --- | --- |
| PEIS の `fi` 1.5・7 MHz、`ff` 1.5 MHz、GEIS の `fi` 1.5 MHz、MB 内 PEIS の開始周波数 1.5 MHz | 保持 | `fi (1.500 MHz) must be <= 1.000 MHz ! Set fi to 1.000 MHz and continue ?` などの確認が出て、1.000 MHz で保存 |
| PEIS の `fi` 7.5・10 MHz、GEIS の `fi` 7.5 MHz、MB 内 PEIS の開始周波数 7.5 MHz | 11.72.4 は保持。11.50・11.62.9 は 7.000 MHz で保存（11.62.9 は `fi (7.500 MHz) must be <= 7.000 MHz ! Set fi to 7.000 MHz and continue ?` などの確認） | 確認が出て、1.000 MHz で保存 |
| PEIS の `fi` 1 MHz・1000 kHz | 保持 | 保持 |
| PEIS の `fi` 1001 kHz | 保持 | 確認なしで保持 |
| CP の `Bandwidth` 7 | 保持 | 保持 |
| CP の `Bandwidth` 8・9 | 保持 | `bandwidth 8 is not available and will be replaced by 7 !` などの通知が出て 7 |
| CP の `Bandwidth` 10 | 通知が出て 9 | 通知が出て 7 |
| CP の `I Range` 100 nA・10 nA | アナログフィルターがないため確定を拒否 | `shunt 100 nA is not available and will be replaced by 10 mA !` などの通知が出て 10 mA |
| CP の `I Range` 1 A・100 mA | 保持 | 保持 |
| CP の `I Range` 10 A・400 mA（存在しないレンジ） | 通知が出て 10 mA | 通知が出て 10 mA |
| CP の `I Range` 1 nA | 通知なしで 100 uA | 通知なしで 100 uA |
| CP の `E range` ±10 V・±20 V | 通知なしで ±5 V | 通知なしで ±5 V |

linter は、ヘッダーの `Device` が `VMP3` か `VMP-300` のとき、機種で違った項目を警告します（`EIS-FREQ-MAX`・`DEVICE-BANDWIDTH`・`DEVICE-I-RANGE`）。VMP-300 の 7 MHz の上限は、バージョン行が 11.50・11.62 のファイルだけに適用します。周波数は単位を換算して比べるため、EC-Lab が見逃した 1001 kHz も VMP3 では警告します。両機種で同じだった項目（存在しないレンジ、`E range`）と、VMP-300 の低電流レンジに必要なフィルター設定は検査していません。Lean のテスト（`MpsLintTests/Device.lean`）が上表の各例を検査します。
