# EC-Lab の OLECOM MODE で MPS を検証する

Windows 版 **EC-Lab 11.62.9、オフラインの仮想 VMP-300、CH12** で確認した手順です。Python から EC-Lab に設定を読み込ませ、同じ画面で対象手法を確定し、保存された値を元の MPS と比較します。測定の開始はこの手順に含みません。

EC-Lab 11.72.4 でも同じ手順で動きます。違いは次の3点です。

- Messages 欄は既定で表示されません。**View → Messages** で表示してから読み込みます。
- 仮想装置は **Config → Virtual Potentiostat…** で追加・変更します。一覧で機種を選び、**Add** で追加、**Modify** で選択中の仮想装置を置き換えます。機種を選ぶと画面の幅が変わり、ボタンの位置もずれるので、押す前に画面を確かめます。
- 複数の EC-Lab を同時に起動していると、COM がどちらに接続したか画面からはわかりません。検証する版だけを起動します。COM は起動中の EC-Lab に接続し、どれも起動していなければレジストリの `LocalServer32` に登録された版（検証した PC では 11.62）を起動します。

EC-Lab 11.50 でも同じ手順で動きます。違いは次のとおりです。

- ヘッダーの `Device :` がチャンネルの機種と違うファイルは読み込みません。`LoadSettings` は `0` を返し、チャンネルの設定は変わりません。11.62・11.72 は機種が違っても読み込みます。
- 11.62・11.72 形式の MB 制限スロット（`lim1_Qprev_pct` 行）を含むファイルは、読み込みますが確定を拒否します。バージョン行の値は影響しません。
- Experiment メニューの項目が2つ多いですが、Save Settings As の命令番号は 11.62・11.72 と同じ `10` です。
- 時間を `0:05:0.0000` のような書式で保存します。

仮想装置の一覧は、同じ PC にインストールした版の間で共有されます。ある版で追加した仮想 VMP3 は、ほかの版の装置一覧にも表示されます。**Config → Virtual Potentiostat…** の命令番号は版で違います（11.50 は `245`、11.62 は `244`、11.72 は `239`）。

**同じ Windows セッションを他の人やエージェントが操作中なら、引き継ぎまで COM 接続も GUI 操作も待ちます。** `LoadSettings` は指定チャンネルの設定を書き換えます。待機中でも、手元のコピーで lint、変異ファイルの生成、過去の保存結果との比較はできます。

## 1. Windows 側の準備

1. EC-Lab で **Virtual Mode** の VMP-300 を選び、タイトルまたは装置表示で **off line**、選択チャンネルで **channel 12** を確認します。以下の例は、装置一覧の先頭（COM 番号 `0`）がこの仮想装置である場合に使います。機種名だけでは同型の実機と区別できません。
2. CH12 の現在の設定を置き換えてよいことを確認します。残す設定があれば **Experiment → Save Settings As…** で作業フォルダーに別名保存し、復元に使うファイルを記録します。
3. Windows 上にこのリポジトリのコピーを用意します。最初の入力には `dataset/vmp300/linked.mps` を使います。他の PC から操作する場合も、Python と EC-Lab は同じ Windows セッションで動かし、入力のパスは Windows から参照できるものを使います。
4. PowerShell をリポジトリのルートで開きます。以下は Python 3.12 の例です。すでに `comtypes` が使える環境があれば、その `python.exe` を `$py` に指定して先に進めます。

```powershell
$venv = Join-Path $env:LOCALAPPDATA 'mps-lint-olecom-venv'
py -3.12 -m venv $venv
$py = Join-Path $venv 'Scripts\python.exe'
& $py -m pip install comtypes
& $py
```

### 初回接続で「クラス未登録」になるとき

`CreateObject` が `0x80040154`（Class not registered）で失敗した場合は、EC-Lab の COM サーバー登録を確認します。登録が必要なら、対象バージョンのインストールフォルダーで**管理者 PowerShell**を開き、次を一度実行します。その後、通常権限の PowerShell と Python で接続をやり直します。複数版がある PC では、登録した実行ファイルと、接続後の EC-Lab のタイトルに表示される版を照合します。[BioLogic の OLE-COM 操作マニュアル（登録手順）](https://my.biologic.net/documents/bt-lab-and-ec-lab-ole-com-user-manual/)

```powershell
.\EClab.exe /regserver
```

## 2. 既知の正常例を COM で読み込む

Python の対話プロンプトに以下を入力します。接続中は EC-Lab のステータスバーに **OLECOM mode** が表示されます。装置番号もチャンネル番号も 0 始まりです。**画面の CH12 は引数 `11`** です。設定ファイル内の手法番号や MB の `Ns` はこの引数に使いません。

```python
from pathlib import Path
from comtypes.client import CreateObject

ec = CreateObject("EClabCOM.EClabExe")
device, channel = 0, 11
print(ec.GetDeviceType(device))
```

11.62.9 の検証時には、`GetDeviceType(0)` の戻り値の先頭要素が `"VMP-300"` でした。画面でも仮想装置・CH12 を確認してから、同じ Python セッションで次に進みます。

```python
def load_mps(filename):
    path = Path(filename).resolve(strict=True)
    if ec.GetDeviceType(device)[0] != "VMP-300":
        raise RuntimeError("Unexpected EC-Lab device")
    result = ec.LoadSettings(device, channel, str(path))
    print(path.name, "LoadSettings =", result)
    return result

load_mps("dataset/vmp300/linked.mps")
```

`1` は読み込み成功、`0` は読み込み失敗です。`LoadSettings` は読み込みに続けて設定の確定（Accept）まで行いますが、確定を拒否した設定にも `1` を返します。確定の成否は EC-Lab の画面で確かめます（手順3）。例外が出た場合は HRESULT と発生した呼び出しを記録します。`0` または例外の場合は、画面に残っている設定をそのケースの結果として保存せず、対象・入力パス・表示メッセージを確認します。Python は開いたまま、接続中の EC-Lab ウィンドウに切り替えます。

## 3. 確定の成否を確かめ、別名保存する

1. 既知の正常例では、手法1が OCV、手法12が MB、手法13が手法12に戻る Loop であることを確認します。まず読み込み直後の設定を **Experiment → Save Settings As…** で作業フォルダーの `baseline-saved.mps` に保存します。手順4の比較で、手法の行と値が一致することを確認できます。
2. 試験する MPS を同じ Python の `load_mps(...)` で **1件ずつ**読み込みます。戻り値が `1` なら、EC-Lab で変更対象の**手法**を選びます。MB や GCPL は対象の **Ns** も選び、値と単位を読み取ります。
3. ステータスバーのモード表示を見ます。**Read mode** なら EC-Lab は確定済みです。赤い **Modify mode** のままなら確定を拒否しています。理由は画面下の Messages 欄の最新行に出るので、手法・Ns・メッセージを記録します。このケースの判定は「確定時に拒否」です。Modify mode のままでも、次のファイルは `load_mps(...)` で読み込めました。OLECOM モード中の EC-Lab は、`Force dt1 (s) to 0 and continue ?` などの確認に自動で YES と答えます。こうした補正は手順4の保存値で判断します。
4. 確定できた場合は **Read mode** に戻ったことを確認し、**Experiment → Save Settings As…** でケースごとに新しい `.mps` に保存します。画面の値と保存値の両方を記録します。たとえば PEIS の振幅に `abc` を入れた例は、画面では 0.1 mV、保存値は 0.0 mV でした。
5. 全ケースの終了時、引き続き自分が操作を担当している間に、手順1で記録した元設定を同じ `load_mps(...)` で復元します。戻り値と CH12 の画面を確認し、Read mode に戻して Python を `exit()` で閉じます。検証開始時の設定が既知の正常例だった場合は `dataset/vmp300/linked.mps` が復元対象です。

**戻り値と確定の成否は別々に記録します。** 過去の変異試験は9件すべてで `LoadSettings = 1` でした。そのうち BCD の両段を充電にした例と、MB の有効な Time 上限を 0 h にした例は確定を拒否されています。この2例は読み込み直後に Messages 欄へ拒否理由が記録され、チャンネルは Modify mode のままでした。[9件の変更内容と観測結果](https://github.com/ks250206/mps-lint/blob/main/dataset/README.md)

多数の変異を確認するときは、手順2〜4を [dataset/ec_lab_native.py](https://github.com/ks250206/mps-lint/blob/main/dataset/ec_lab_native.py) が自動で行います。Messages 欄の新しい行とモード表示で確定の成否を判定し、確定した場合は Save Settings As の画面を操作して再保存します。COM が接続した EC-Lab の画面を選び、各ファイルの前にステータスバーのチャンネル番号を確かめます。`RunChannel` は呼ばず、停止中でないチャンネルには読み込みません。使い方は [データセットの説明](https://github.com/ks250206/mps-lint/blob/main/dataset/README.md) にあります。

## 4. 保存結果を比較し、lint の診断と照合する

以下は Windows のリポジトリルートで実行する例です。別の PowerShell を開き、保存先には例として `$env:TEMP` を使っています。Mac や Linux に合成入力と検証結果がある場合は `py -3.12` を `python3` に置き換え、各ファイルのローカルパスを渡します。

```powershell
py -3.12 dataset/mutation_pilot.py compare dataset/vmp300/linked.mps "$env:TEMP\baseline-saved.mps"
```

`compare` は手法名・順序、行ラベル、各セルを比較し、数値と時間の同値な表記を正規化します。一致は終了コード `0`、差分ありは `1` です。変異試験では第1引数に**その変異の入力ファイル**、第2引数に**そのケースの再保存ファイル**を渡します。差分は対象のセルが有効かどうかまで読んで判定します。

| EC-Lab での観測 | linter に期待する結果 |
| --- | --- |
| GUI の Accept が対象の条件を拒否 | 該当する行・列にエラー |
| Accept 成功、有効な設定が別の値・単位で保存された | 該当する行・列に警告 |
| Accept 成功、値・単位を保持（`+12` → `12` など同値な表記を含む） | その変更に対する診断なし |
| 無効な欄だけを書き換え、有効条件は同じ | その欄の差を記録。有効値の補正としては数えない |

既存9ケースの再生成と、過去の観測結果に対する採点は、EC-Lab を操作せずに実行できます。以下は macOS / Linux のリポジトリルートでの例です。`generate` は新しいディレクトリに書き出します。`accept` は確定の可否とエラーを、`preserve` は有効値の補正に対する警告まで採点します。

```sh
work=$(mktemp -d)
python3 dataset/mutation_pilot.py generate "$work/mutants"
lake build
python3 dataset/mutation_pilot.py score .lake/build/bin/mps-lint --criterion accept
python3 dataset/mutation_pilot.py score .lake/build/bin/mps-lint --criterion preserve
```

## Claude への引き継ぎ例

> EC-Lab 11.62.9 の仮想 VMP-300・CH12 で、合成 MPS の設定を検証してください。先の操作者から引き継いだ後、off line と対象チャンネルを画面で確認してください。測定は開始せず、各ケースについて「入力名／手法・Ns・欄／LoadSettings 戻り値／Accept の成否・エラー原文／画面値／再保存値／lint 診断」を報告してください。確認できなかった段階は「未確認」としてください。

公開する記録には合成例の設定項目と観測結果を使います。機密 MPS、`refs/` の内容、EC-Lab がヘッダーに追記した装置情報やローカルパスを含む再保存ファイルは、手元の作業フォルダーで扱います。
