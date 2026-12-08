# mps-lint

[![CI](https://github.com/ks250206/mps-lint/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ks250206/mps-lint/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/ks250206/mps-lint)](https://github.com/ks250206/mps-lint/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/ks250206/mps-lint/total)](https://github.com/ks250206/mps-lint/releases)
[![License](https://img.shields.io/github/license/ks250206/mps-lint)](LICENSE)

[English](README.en.md) | 日本語

Bio-Logic EC-Lab・BT-Lab の実験設定ファイル（`.mps`）を読み、構文と手法間・ステップ間の整合性を検査する Lean 4 製 CLI です。機器への接続は不要です。

```sh
lake build
.lake/build/bin/mps-lint experiment.mps
.lake/build/bin/mps-lint --summary experiment.mps another.mps
.lake/build/bin/mps-lint --strict experiment.mps
lake test
```

通常は診断だけを標準エラーに出力します。各診断はファイル名、1始まりの行番号、診断コード、理由を含みます。検査範囲と設定値の自動補正に関する警告には、コードの前に `warning:` が付きます。`--summary` を付けると手法の順序、シーケンス表の列数、Modulo Bat の各ステップの制御モードを標準出力に表示します。終了コードは正常が `0`、エラーの診断ありが `1`、引数または読み込みエラーが `2` です。警告だけなら `0` で、`--strict` を付けると警告も `1` になります。複数ファイルを指定すると全件を処理します。

## インストール

[GitHub のリリース](https://github.com/ks250206/mps-lint/releases/latest)に Rust 版のビルド済みバイナリがあります。使う環境のアーカイブを1つダウンロードして展開してください。アーカイブには `mps-lint`（Windows は `mps-lint.exe`）、`README.md`、`LICENSE` が入っています。Lean や Rust のツールチェーンは不要です。

| 環境 | アーカイブ |
| --- | --- |
| macOS（Apple Silicon） | `mps-lint-vX.Y.Z-aarch64-apple-darwin.tar.gz` |
| Windows（x64） | `mps-lint-vX.Y.Z-x86_64-pc-windows-msvc.zip` |
| Linux（x64、静的リンク） | `mps-lint-vX.Y.Z-x86_64-unknown-linux-musl.tar.gz` |

```sh
gh release download --repo ks250206/mps-lint --pattern '*-aarch64-apple-darwin.tar.gz' --pattern SHA256SUMS.txt
tar -xzf mps-lint-v*-aarch64-apple-darwin.tar.gz
./mps-lint-v*-aarch64-apple-darwin/mps-lint experiment.mps
```

バイナリにはコード署名がありません。

- macOS でブラウザからダウンロードした場合は、Gatekeeper が実行を止めます。展開後に `xattr -d com.apple.quarantine ./mps-lint` で隔離属性を外してください。`curl` や `gh release download` で取得した場合は属性が付かないため不要です。
- Windows では SmartScreen が警告を出すことがあります。「詳細情報」→「実行」で起動できます。

ダウンロードしたアーカイブは、`SHA256SUMS.txt` のハッシュと、リリース用ワークフローが付けたビルド来歴（attestation）で確かめられます。

```sh
shasum -a 256 -c SHA256SUMS.txt --ignore-missing   # Linux: sha256sum -c SHA256SUMS.txt --ignore-missing
gh attestation verify mps-lint-v0.1.0-aarch64-apple-darwin.tar.gz -R ks250206/mps-lint
```

Windows の PowerShell では、`Get-FileHash mps-lint-v0.1.0-x86_64-pc-windows-msvc.zip -Algorithm SHA256` の値を `SHA256SUMS.txt` と比べます。

## Rust 版（単体バイナリ）

[`rust/`](rust/) に同じ検査を Rust へ移植したクレートがあります。外部依存はなく、リリースビルドは約 360 KB の単体バイナリです（Lean 版は約 4 MB。macOS arm64 で `opt-level = "s"`、LTO、`codegen-units = 1`、`strip`、`panic = "abort"`）。Lean 版を基準とし、診断の文言・順序・行番号、標準出力と標準エラーの分け方、終了コードがバイト単位で一致するように保っています。

```sh
cargo build --release --manifest-path rust/Cargo.toml
rust/target/release/mps-lint experiment.mps
rust/target/release/mps-lint --summary --assume-ec-lab=11.50 experiment.mps
cargo test --manifest-path rust/Cargo.toml
```

オプションと出力は Lean 版と同じです。`dataset/mutants.py` と `dataset/mutation_pilot.py score` の `--linter` にもそのまま渡せます。`cargo test` には `MpsLintTests/` の回帰テストを移植したものと、CLI の出力先・終了コードのテストが入っています。

### Lean 版との一致確認

```sh
python3 scripts/parity.py
```

`lake build` と `cargo build --release` を実行してから、両方のバイナリを同じ引数・作業ディレクトリで起動し、標準出力・標準エラー・終了コードを比較します。

| 区分 | 入力 |
| --- | --- |
| `repo` | リポジトリ内の全 `.mps`。オプションなし、`--strict`、`--summary`、各 `--assume-ec-lab`、それらの組み合わせ |
| `mutants` | `dataset/catalog/*.jsonl` の全変異（`mutants.py materialize` で生成）。そのまま、`--summary --strict`、機種を入れ替えた版（VMP-300 と VMP3）、バージョン行なし（単独、`--assume-ec-lab=11.50`、`--assume-ec-lab=11.72`）、BT-Lab 版、300件ずつの一括実行 |
| `labels` | `dataset/labels/*.jsonl` のラベル付き変異（11.50 用の元ファイルによるものを含む）。`mutants` と同じ組み合わせ |
| `extra` | `--extra` で指定したリポジトリ外の `.mps`（その場で読み、コピーしない）。各オプションの組み合わせと `mutants` と同じ変形版 |
| `cli` | `--help`、不正なオプション、ファイルなし、ディレクトリ、読み取り権限なし、シンボリックリンクのループ、長すぎる名前、UTF-8 でない名前など |
| `edge` | 空ファイル、BOM のみ、不正な UTF-8、ヘッダーなし、CR 改行、壊れた表、巨大な数、`_` 区切りの数、7 MHz 前後の VMP-300 の EIS 周波数などの手作りの入力 |
| `fuzz` | リポジトリの `.mps` を乱数で編集した入力（既定 3000 件、`--seed` で固定） |

一致しないケースがあれば差分を表示し、終了コード 1 を返します。最後に、Lean の規則に現れる診断コードのうち一度も出力されなかったものを表示します。Lean 側の規則を変えたときはこの確認を実行し、Rust 側を合わせてください。[CI](.github/workflows/ci.yml) は main への push と pull request ごとに、リポジトリ内の入力すべてでこの確認を実行します。`--no-build` で既存のビルドを使い、`--fuzz N` で乱数入力の数、`--keep DIR` で入力の保存先、`--lean`・`--rust` で比較するバイナリ、`--extra` で追加のファイルやグロブ（例: `--extra '/path/to/case-*/*.mps'`）を指定できます。

## MPS 作成スキル

```sh
npx skills add ks250206/mps-lint --skill biologic-mps
```

[biologic-mps](skills/biologic-mps/SKILL.md) には、順序付きの設定から MPS を生成して本 CLI で検査する Python スクリプトと、[6手法を連結する設定例](skills/biologic-mps/examples/linked-cccv-peis.json)があります。CLI は別途 `lake build` でビルドします。

生成済みの連結例は [VMP3・EC-Lab 11.50 用](output/OCV_PEIS_BCD_GCPL_MB_LOOP_VMP3_11p50.mps) と [VMP-300・EC-Lab 11.62 系用](output/OCV_PEIS_BCD_GCPL_MB_LOOP_VMP300_11p62.mps) です。両方とも OCV → PEIS → BCD → GCPL → MB → Loop の順で、MB 内は CC-CV → PEIS、Loop は手法5の MB に1回戻ります。

## 検査内容

回帰テストには、仮想 VMP-300 の EC-Lab 11.62.9 で読み込みを確認した合成 MPS 13件を使用しています。単独手法12件と、Loop を含む13手法の連結例があります。EC-Lab 11.72.4 でも13件とも確定され、連結例の再保存はバージョン行とファイルパスを除いて 11.62.9 と同一でした。11.72.4 と 11.62.9 の仮想 VMP3 でも13件とも確定され、手法部分は VMP-300 と同じ内容で保存されました。EC-Lab 11.50 の仮想 VMP3 では、MB の `lim1_Qprev_pct` 行を除き、バージョン行と機種を書き換えた13件が確定されました。[データセットと検証条件](dataset/README.md)

Python から EC-Lab に MPS を読み込ませ、確定の成否を確かめて保存値を照合する手順は、[OLECOM MODE 操作マニュアル](skills/biologic-mps/references/ec-lab-ole-com.md)にまとめています。

| 対象 | 検査 |
| --- | --- |
| 共通構造 | 先頭識別子、宣言手法数、1からの手法番号、手法名。シーケンス表は0からの `Ns` と各行の列数を照合 |
| 連結手法の Loop | `goto Ne` が先行する手法に対応するか、`nt times` が非負整数か |
| Modulo Bat | 各列の制御モード、行ラベルの重複、`lim_nb` と `rec_nb` がそれぞれ0〜3か。有効な制限の種類・アクションと記録条件の種類を検査。Time、Ewe、I では数値と単位欄も検査 |
| MB 内部の分岐 | Loop の `ctrl_seq` が同じ MB 内の先行シーケンスを指すか、繰り返し回数が非負整数か。有効な `Goto sequence` は同じ MB 内の参照先の存在を検査 |
| MB の時間と保存書式 | 有効な Time 制限は正の時間が必要。EC-Lab 11.50・11.62・11.72 系は、保存された制限・記録スロットの行順も検査。11.62・11.72 系の制限スロットには `lim1_Qprev_pct` 等の行が加わる |
| MB の制御値 | CC の直接電流指定と CV の設定値、PEIS の設定値と正の開始・終了周波数を検査。CC-CV は CC の電流と単位（容量基準なら正の係数 N）、CV への切替電圧と単位、非負の終了電流と単位を検査 |
| Modular Galvano（MG）・Modular Potentio（MP） | 各列の `Mode` が0〜2か、モードに応じた時間・設定値・掃引の両端と速度・単位を検査。有効な繰り返しは先行する列への参照が必要。保存された I Range と Bandwidth は各列で照合 |
| GCPL・CA・CP | ステップ時間と有効な繰り返しの参照先を検査。通常の GCPL は `EM (V)` に数値、`EL (V)` に数値または `pass` が必要。EC-Lab 11.50・11.62・11.72 系では `delta SoC (%)` 行の位置も検査。終了指示 `9999` を許容 |
| PEIS・GEIS | 開始・終了周波数が正か、単位が Hz 系か、有効な繰り返しの参照先が存在するかを検査 |
| Wait | 時間指定形式（`select = 1`）の待機時間と、起点の手法を指定した場合の参照先を検査 |
| CCCV cycling | 各列で有効な Apply・Hold・Rest とグローバル制限について、条件数（最大4）、条件の種類・数値、制限の比較欄を検査。指定した戻り先が現在または過去のシーケンスかを検査 |
| Battery Capacity Determination（BCD）・Open Circuit Voltage（OCV） | BCD は `t1`、`EM1`・`EM2` と両段の電流方向を検査。各段の `Set I/C` に従い、直接指定なら符号付き電流、容量基準なら正の係数と方向欄を読む。OCV は休止時間 `tR` を検査 |
| Tafel Plot・CV・LSV | 掃引速度が正の数値か、単位欄に入力があるかを検査 |
| External Application | アプリケーション名の入力を確認 |

番号は手法とシーケンスで意味が違います。たとえば「手法2の MB 内で Ns 0 に戻る」のと、「手法3の Loop から手法1に戻る」のは別々に検査されます。MB の制限・記録条件は各列で有効な件数だけを検査します。

MB・MG・MP の `Ns` 行が省略され、全パラメーターが1列の場合は、その列を `Ns 0` として同じ検査を適用します。`--summary` にも1シーケンスと表示します。複数列があるのに `Ns` 行が欠けている場合は MB で `MB-NS`、MG・MP で `MOD-NS` を報告します。

## 検査範囲の警告

固有の規則がない部分も、ファイルとしては正しい可能性があります。そのため次の場合はエラーではなく警告を出し、どこが未検査かを示します。

| コード | 対象 | 意味 |
| --- | --- | --- |
| `COVERAGE-TECHNIQUE` | 「検査内容」の表にない手法名 | 共通の構造だけを検査し、値は解釈していない。名前は完全一致で判定するため、GCPL2 などの派生手法もここに入る |
| `COVERAGE-MB-MODE` | MB の `ctrl_type` が CP・CR・GEIS（11.72.4 が保持した種類）、またはバージョンのないファイルで CC・CV・CC-CV・PEIS・Loop・Rest 以外 | その列の制御値は未検査。制限と記録条件は検査する |
| `COVERAGE-MB-LIMIT` | 有効な MB 制限の種類が `Time, Ewe, Ece, Ewe-Ece, I, \|I\|, \|Q\|, Power` 以外 | 11.72.4 で保持を確かめた種類ではない。11.72.4 は未知の種類を Time に置き換えた |
| `COVERAGE-MB-RECORD` | 有効な MB 記録条件の種類が `Time, Ewe` 以外の制限の種類（`I` など） | 保持を確かめた記録の種類ではない。未知の名前は `MB-RECORD-TYPE` |
| `COVERAGE-LAYOUT` | GCPL と MB の行順 | BT-Lab のファイル、バージョンのない EC-Lab のファイル、11.50・11.62・11.72 系以外の EC-Lab では行順を検査していない |

## EC-Lab 11.50・11.62・11.72 の設定値の補正

EC-Lab 11.50・11.62・11.72 のファイル（または `--assume-ec-lab` でこれらの版が適用されるファイル）では、Loop の飛び先 `+12` を手法12として検査します。先行手法への参照であることも確認します。以下は仮想 VMP-300・11.62.9 での観測に基づく警告です。11.72.4 でも、ラベル付きの変異81件すべてで確定の成否と保存値が 11.62.9 と一致したため、同じ警告を出します。11.50 では、同じ81件を 11.50 用の元ファイル（MB の `lim1_Qprev_pct` 行がない）に移して確かめ、81件すべてが一致しました。

| コード | 対象 |
| --- | --- |
| `GCPL-NS0` | GCPL の Ns 0 で `Is, t1, dE1, dt1, EM, tM, Im, dI/dt, dq, dtq, dQM, dxM` のどれかが非ゼロ。Ns 0 は休止（`tR`）だけの段で、EC-Lab はこれらを 0 にした。最初の電流段は Ns 1 に置く |
| `GCPL-LOOP-TARGET` | GCPL の `nc cycles` が正で `goto Ns'` が 0。EC-Lab 11.72.4 は「Ns' must be > 0」として `goto Ns'` と `nc cycles` を 0 に戻した |
| `MB-TIME-UNIT` | 有効な Time 制限の単位が選択肢 `d, h, mn, s, ms` の範囲外 |
| `MB-PEIS-FREQ-UNIT` | MB 内 PEIS の開始・終了周波数の単位が選択肢 `MHz, kHz, Hz, mHz, uHz` の範囲外 |
| `PEIS-AMPLITUDE` | 通常の PEIS の Single sine モードで `Va (mV)` に数値として読めない文字列がある |
| `NATIVE-ROWS` | OCV・CA・CP・CV・LSV・PEIS（Single sine）・GEIS（Single sine）・BCD・GCPL・Loop の行ラベルの並びが、3つの版の保存ファイルと違う。EC-Lab 11.72.4 は行をラベルで読み、CV の `Reverse scan`（正しくは `Reverse Scan`）を読まずに既定値 0 で保存した |
| `MB-ACTION` | 有効な MB 制限の動作が `Next sequence, Goto sequence, Stop` 以外。11.72.4 は `End technique` や未知の名前を `Next sequence` に置き換えた（`Stop experiment`・`Stop technique` は `Stop` として保持） |
| `MB-LIMIT-TYPE` | 有効な MB 制限の種類が `Q`。11.72.4 は `\|Q\|` として保存した |
| `MB-MODE` | MB の `ctrl_type` が 11.72.4 の保持した種類（CC・CV・CC-CV・Rest・CP・CR・PEIS・GEIS・Loop）以外。CA・OCV・未知の名前は CC になった |
| `MB-SIGN` | MB の CC・CC-CV で、絶対電流の `ctrl1_val` が負。11.72.4 は向きを `charge/discharge` で決め、Discharge の負の値を正の値で保存した |
| `MB-CC-REFERENCE` | MB の CC の `ctrl1_val_vs` が空欄か `Ictrl`。EC-Lab は空欄を列によって `<None>` か `Ictrl`（直前の制御電流に対する相対値）で埋め、`Ictrl` には「it will not be possible to apply I vs. Ictrl」と注記した。絶対電流は `<None>` と書く |
| `VS-REFERENCE` | 手法の `vs.` 行、MB の CC・CV の `ctrl1_val_vs` が空欄、または電位で `Ref, Eoc, Ectrl, Emeas`・電流で `<None>, Ictrl` 以外。EC-Lab は `Li` を `Eoc`、CC の `Ref` を `<None>` にした。空欄の CV の `vs.` と MB の CV の基準は `Eoc` になった |
| `MB-LIMIT-UNIT` | 有効な MB 制限・記録条件の単位が種類の量と合わない（Ewe・Ece・Ewe-Ece は `V, mV`、I・\|I\| は電流、\|Q\| は `mA.h` などの電荷）。EC-Lab は数値を残して単位だけを置き換えた（\|I\| の `V` は `mA`、`mAh` は `mA.h`） |
| `MB-RECORD-TYPE` | 有効な MB 記録条件の種類が未知の名前。EC-Lab は `Time` にした |
| `MB-COMP` | 有効な MB 制限（Time 以外）の比較が `<`・`>` 以外。EC-Lab 11.50 は `>=` と `=>` を `<` にした（停止条件が逆になる） |
| `MB-DIRECTION` | MB の CC・CC-CV の `charge/discharge` が `Charge`・`Discharge` 以外。EC-Lab 11.50 は `charge`（小文字）や `Plating` を `Discharge` にした |
| `DECIMALS` | MB の `ctrl1_val`〜`ctrl3_val`、有効な MB 制限・記録条件の値、GCPL の `Is` で、小数部が4桁以上（末尾の0は数えない）。EC-Lab 11.50 は小数3桁に丸めて保存した（`0.0785` → `0.079`、`3.6125` → `3.612`）。`78.5` と小さい単位で書けば保持される |

Time 制限の比較が `>` 以外のときは `MB-TIME-COMP` をエラーとして報告します。EC-Lab は「Only '>' is allowed with time limits」として確定を拒否しました。MB の CC・CC-CV で `Apply I/C` が `I` のとき、`ctrl1_val_unit` が電流の単位でなければ `MB-UNIT` をエラーとして報告します（EC-Lab 11.50 は `xA` を数値はそのまま `mA` にし、`I Range` も 100 uA から 100 mA に上げて確定しました。値が1000倍になるため、補正ではなく誤りとして扱います）。

`GCPL-NS0` は3つの版で、変異ラベルとゼロコンテキスト試験のファイルで確かめました（休止だけの段でも Ns 1 以降なら `dt1` は保持）。空欄の CV の `vs.` も3つの版で `Eoc` になりました。`GCPL-LOOP-TARGET`、`NATIVE-ROWS` から `MB-RECORD-TYPE` までの行、`MB-TIME-COMP` は、11.72.4 と 11.50 の仮想 VMP-300 に同じ71件の試験ファイルを読み込ませて確かめ、確定の成否と保存値がすべて一致しました（`MB-TIME-UNIT`・`MB-PEIS-FREQ-UNIT`・`PEIS-AMPLITUDE` は変異ラベルで3つの版を確認済み）。11.62 でも同じ扱いと仮定しています。`DECIMALS`・`MB-COMP`・`MB-DIRECTION` は 11.50 の仮想 VMP3 で観測した置き換えで、11.62・11.72 でも同じと仮定しています（PEIS の `E (V)` などは4桁のまま保持されたので対象外）。11.72.4 で読み込み時に注記がなかったもの（固定の `I Range` を超える電流など）は検査しません。

通常モードは警告を表示して処理を続けます。`--strict` は検査範囲と設定値補正の両方の警告を終了コード `1` として扱います。[ネイティブ検証例と再現手順](dataset/README.md)

## 機種別の上限

ヘッダーの `Device :` が `VMP3` または `VMP-300` のとき、機種にない設定値を警告します。どれも EC-Lab 11.50・11.62.9・11.72.4 の仮想機で、読み込み時に別の値へ置き換えられた設定です。VMP-300 の EIS 周波数の上限だけは版で違ったため、バージョン行（または `--assume-ec-lab`）が 11.50・11.62 のファイルに限って適用します。それ以外の項目は版に依存せず、BT-Lab のファイルにも適用します。

| コード | 対象 | VMP3 | VMP-300 |
| --- | --- | --- | --- |
| `EIS-FREQ-MAX` | PEIS・GEIS の `fi`・`ff`、MB 内 PEIS の開始・終了周波数 | 1 MHz を超える値。EC-Lab は確認を出して 1 MHz にした | 11.50・11.62 のファイルで 7 MHz を超える値。EC-Lab 11.50・11.62.9 は 7 MHz にした。11.72.4 は 10 MHz も保持したので、11.72 では警告しない |
| `DEVICE-BANDWIDTH` | 全手法の `Bandwidth`（各列） | 7 を超える値。EC-Lab は 7 にした | 9 を超える値。EC-Lab は 9 にした |
| `DEVICE-I-RANGE` | 全手法の `I Range`（各列） | `100 nA`・`10 nA`。EC-Lab は `10 mA` にした。選択肢名（`Auto, 1 A, 100 mA, 10 mA, 1 mA, 100 uA, 10 uA, 1 uA`）以外も警告 | 選択肢名（上の名前と `100 nA, 10 nA`）以外。11.72.4 は `100 µA` を `10 mA` に置き換えた。正しくは `100 uA` |

周波数は単位を換算して厳密に比較します。`1001.000 kHz` も VMP3 では警告します。EC-Lab は3つの版とも MHz 単位の値だけを 1 MHz に直し、この値はそのまま保存しました。VMP-300 の `100 nA`・`10 nA` は、アナログフィルター（`Ewe,I filtering`）が `<None>` のファイルでは確定を拒否されました。この条件は検査していません。[機種別の観測結果](dataset/README.md)

## 対応する書式と範囲

先頭行は `EC-LAB SETTING FILE` と `BT-LAB SETTING FILE` に対応します。CRLF・LF、UTF-8 BOM の有無に対応します。`Ns` 表のラベルとセルは20バイト幅として分割し、途中の空欄を保持します。各フィールドを UTF-8 として読めない場合は1バイトずつ文字に対応させるため、非 UTF-8 の単位記号が後続列をずらしません。旧形式の任意の日本語文字列については文字コードを自動判定していません。MB・MG・MP 以外で `Ns` のない手法ではラベル以降を1つの値として扱い、長い文字列も保持します。

未知の手法・行・制御モードも読み込み、共通の構造検査を適用します。対応済みの手法に未知の行が追加されても、その行だけを理由に警告は出ません。固有の意味まで検査する範囲は「検査内容」の表のとおりです。数値・単位欄の検査はその表の条件と書式を対象とします。機種別の許容レンジは「機種別の上限」の項目だけを判定し、実験条件の妥当性は判定しません。

`MpsLint.parse` はバイト列から行番号付きの手法・パラメーター行・セルを取り出し、`MpsLint.lint` はエラーと警告を区別した診断配列を返します。Lean から名前付きフィールドで構築する場合、`Diagnostic.severity` の既定値は `.error`、`Document.software` の既定値は `.ecLab` です。旧版の3引数の位置指定コンストラクタ（`⟨…⟩` や `.mk`）を使うコードには、それぞれ末尾にこの第4引数を追加してください。回帰テストはコード内で組み立てた設定と同梱の合成 MPS を使って実行できます。Rust 版ではクレート `mps_lint` の `parse`（バイト列と `--assume-ec-lab` 相当のリリース）と `lint` が同じ役割です。

EC-Lab の保存バージョンはヘッダーの `EC-LAB for windows v… (software)` から読みます。EC-Lab のバージョンを特定できない場合は、GCPL と MB の行順について `COVERAGE-LAYOUT` を出します。例えば `mps-lint --assume-ec-lab=11.50 file.mps` で対象の行順を検査できます。`11.50`・`11.62`・`11.72` が指定できます。ファイル内にバージョンがあればそちらを使います。

## ソース構成

| モジュール | 担当 |
| --- | --- |
| `MpsLint/Model.lean`・`Parser.lean` | 行・セル・手法・診断の型と、設定ファイルからそれらを読み取る処理 |
| `MpsLint/Rules/Fields.lean`・`Sequences.lean` | 必須値・数値・時間の検査と、シーケンス表の形・列番号・参照先の検査 |
| `MpsLint/Rules/Linked.lean` | 複数の手法にまたがる Loop と Wait の参照 |
| `MpsLint/Rules/EcLabLayout.lean` | EC-Lab 11.50・11.62・11.72 系の MB と GCPL の行順 |
| `MpsLint/Rules/Device.lean` | ヘッダーの `Device` に応じた EIS 周波数・Bandwidth・I Range の上限 |
| `MpsLint/Rules/ModularControl.lean`・`ModuloBat.lean`・`Cccv.lean` | MG・MP のモード別制御、MB の制御と条件、CCCV の段階ごとの条件 |
| `MpsLint/Rules/Standard.lean` | OCV、CV、EIS などの手法別パラメーターと繰り返し |
| `MpsLint/Lint.lean`・`Main.lean` | 手法に対応する規則の適用と診断の集約、CLI の入出力 |
| `rust/src/` | Rust 版。`text.rs` は Lean の文字列・数値の扱い（`String.toNat?` の `_` 区切り、ASCII のみの大文字小文字変換、厳密な UTF-8 判定など）を再現し、他のモジュールは同名の Lean ファイルに1対1で対応 |
| `rust/tests/`・`scripts/parity.py` | 移植した回帰テストと CLI のテスト、Lean 版との出力一致の確認 |

`MpsLintTests/` に構文・手法別の回帰テストと、架空の入力を作る共通関数があります。

## Versioning

リリースは [Semantic Versioning 2.0.0](https://semver.org/lang/ja/) に従います。タグは `vX.Y.Z` の形（例: `v0.1.0`。プレリリースは `v0.2.0-rc.1` のように `-` 以降を付けます）で、`v` を除いた部分を `rust/Cargo.toml` の `version` と一致させます。タグを push すると [リリース用ワークフロー](.github/workflows/release.yml) が実行され、macOS（arm64）・Windows（x64）・Linux（x64、musl）向けの Rust 版バイナリと `SHA256SUMS.txt` が GitHub のリリースとして公開されます。タグが SemVer の形でない場合や `rust/Cargo.toml` と一致しない場合は公開しません。

## License

MIT License です。全文は [LICENSE](LICENSE) を参照してください。
