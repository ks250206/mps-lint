# mps-lint

[![CI](https://github.com/ks250206/mps-lint/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ks250206/mps-lint/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/ks250206/mps-lint)](https://github.com/ks250206/mps-lint/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/ks250206/mps-lint/total)](https://github.com/ks250206/mps-lint/releases)
[![License](https://img.shields.io/github/license/ks250206/mps-lint)](LICENSE)

[English](README.en.md) | 日本語

Bio-Logic EC-Lab・BT-Lab の実験設定ファイル（`.mps`）を検査する CLI です。機器にも EC-Lab にも接続せずに、次の2種類の問題を見つけます。

- **エラー**: EC-Lab が読み込みを拒否する設定、壊れた構造（列数の不一致、存在しない手法やステップへの参照など）、数値や単位として読めない値
- **警告**: EC-Lab が読み込み時に別の値に置き換える設定と、検査していない部分

Lean 4 と Rust で同じ検査を実装しています。2つの実装は同じ入力に対して出力と終了コードまでバイト単位で一致し、CI で毎回確かめています。リリースのビルド済みバイナリは Rust 版です。

## インストール

[最新のリリース](https://github.com/ks250206/mps-lint/releases/latest)から使う環境のアーカイブを1つダウンロードして展開します。中身は `mps-lint`（Windows は `mps-lint.exe`）、`README.md`、`README.en.md`、`LICENSE` です。実行に他のソフトウェアは要りません。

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

- macOS でブラウザからダウンロードした場合は Gatekeeper が実行を止めます。展開後に `xattr -d com.apple.quarantine ./mps-lint` を実行してください（`curl` や `gh release download` で取得した場合は不要）。
- Windows では SmartScreen が警告することがあります。「詳細情報」→「実行」で起動できます。

ダウンロードしたファイルは、`SHA256SUMS.txt` のハッシュとリリース用ワークフローのビルド来歴（attestation）で確かめられます。Windows の PowerShell では `Get-FileHash <ファイル> -Algorithm SHA256` の値を `SHA256SUMS.txt` と比べます。

```sh
shasum -a 256 -c SHA256SUMS.txt --ignore-missing   # Linux: sha256sum -c SHA256SUMS.txt --ignore-missing
gh attestation verify mps-lint-v0.1.0-aarch64-apple-darwin.tar.gz -R ks250206/mps-lint
```

ソースからのビルドは[開発](#開発)を参照してください。

## 使い方

```sh
mps-lint experiment.mps                  # 検査する（複数ファイルも可）
mps-lint --summary experiment.mps        # 手法とステップの並びも表示する
mps-lint --strict experiment.mps         # 警告も失敗として扱う
mps-lint --assume-ec-lab=11.50 old.mps   # バージョン行のないファイルを EC-Lab 11.50 用として検査する
```

診断は標準エラーに `ファイル:行: [warning:] コード: 理由` の形で出ます。行番号は1始まりです。EC-Lab が値を置き換える警告では、理由に EC-Lab の動作と正しい書き方が入っています。

```text
example.mps:27: warning: MB-DIRECTION: EC-Lab 11.62 saves charge/discharge 'charge' at Ns 0 as Discharge; write Charge or Discharge
example.mps:46: MB-TIME-COMP: EC-Lab 11.62 rejects comparison '>=' on a Time limit at Ns 0: only '>' is allowed with time limits
```

| オプション | 意味 |
| --- | --- |
| `--summary` | 手法の順序、各シーケンス表の列数、Modulo Bat の各ステップの制御モードを標準出力に表示する |
| `--strict` | 警告があっても終了コードを `1` にする |
| `--assume-ec-lab=11.50`（`11.62`・`11.72`） | ファイルにバージョン行がないとき、その版の行の並びと置き換えを検査する。ファイルに版があればそちらを使う |
| `--` | 以降の引数をすべてファイル名として扱う |
| `-h`・`--help` | 使い方を標準出力に表示して終了する |

終了コードは、エラーなしが `0`（警告だけなら `0`）、エラーありが `1`、引数またはファイル読み込みの失敗が `2` です。

## 対応範囲

- **ファイル**: 先頭行が `EC-LAB SETTING FILE` または `BT-LAB SETTING FILE`。CRLF・LF、UTF-8 BOM の有無に対応。UTF-8 として読めない欄は1バイトを1文字として読むので、Latin-1 の `µ` などで列はずれません。日本語の文字コードは判定しません。
- **EC-Lab の版**: ヘッダーの `EC-LAB for windows v…` から読みます。11.50・11.62・11.72 のファイルでは、行の並びと、EC-Lab が値を置き換える設定まで検査します。それ以外の版、BT-Lab、バージョン行のないファイルでは GCPL と MB の行の並びを検査せず、`COVERAGE-LAYOUT` を出します。
- **機種**: ヘッダーの `Device :` が `VMP3` か `VMP-300` のとき、機種にない値を警告します。
- **手法**: 下の表の手法は値まで検査します。表にない手法、行、制御モードも読み込んで共通の構造を検査し、`COVERAGE-*` の警告で未検査の範囲を示します。
- **検査しないもの**: 実験条件としての妥当性（電池や機器にとって安全か、要求どおりの値か）と、EC-Lab がそのまま受け入れた設定（固定の `I Range` を超える電流など。EC-Lab 11.72.4 は `1 mA` レンジの 2 mA の段を注記なしで読み込んだ）。

| 手法 | 検査 |
| --- | --- |
| 共通 | 先頭行、手法数と手法番号、手法名、シーケンス表（`Ns`）の列番号と各行の列数 |
| Loop（手法間） | `goto Ne` が前の手法を指すか、`nt times` が非負整数か。11.50・11.62・11.72 では `+12` を手法12として読む |
| Modulo Bat（MB） | 各ステップの制御モードと値（CC・CV・CC-CV・PEIS・Loop・Rest）、制限・記録条件（件数0〜3、種類、値と単位、動作。比較は 11.50・11.62・11.72 のファイルのみ）、Time 制限が正か、MB 内の Loop と `Goto sequence` の参照先 |
| Modular Galvano（MG）・Modular Potentio（MP） | 各列の `Mode`（0〜2）とモード別の時間・設定値・掃引、繰り返しの参照先、`I Range` と `Bandwidth` |
| GCPL・CA・CP | ステップ時間と繰り返しの参照先。GCPL の `EM (V)` は数値、`EL (V)` は数値か `pass`。終了指示 `9999` は許容 |
| PEIS・GEIS | 開始・終了周波数が正で Hz 系の単位か、繰り返しの参照先 |
| CCCV cycling | Apply・Hold・Rest とグローバル制限の条件（最大4件）の種類・数値・比較、戻り先 |
| Battery Capacity Determination（BCD）・Open Circuit Voltage（OCV） | BCD の `t1`、`EM1`・`EM2`、両段の電流と方向（直接指定は符号付きの電流、容量基準は正の係数）。OCV の休止時間 `tR` |
| Wait | 待機時間（`select = 1`）と起点の手法 |
| Tafel Plot・CV・LSV | 掃引速度が正の数値か、単位欄 |
| External Application | アプリケーション名 |

参照先の番号は、手法番号（Loop の `goto Ne`）とシーケンス番号（MB 内の `Ns`）を区別して検査します。MB の制限・記録条件は `lim_nb`・`rec_nb` で有効な分だけを検査します。MB・MG・MP で `Ns` 行がなく1列だけの場合は、その列を `Ns 0` として検査します（複数列なのに `Ns` 行がなければ `MB-NS`・`MOD-NS` のエラー）。

## 警告の一覧

エラーは、理由に書かれた点を直してください。警告は次の3種類です。

### EC-Lab が置き換える値（11.50・11.62・11.72）

EC-Lab はこれらのファイルを読み込みますが、値を置き換えて保存します。警告の指示どおりに書けば、値はそのまま保持されます。

| コード | 警告する設定と EC-Lab の動作 |
| --- | --- |
| `GCPL-NS0` | GCPL の Ns 0 で `Is`・`t1`・`dE1`・`dt1`・`EM`・`tM`・`Im`・`dI/dt`・`dq`・`dtq`・`dQM`・`dxM` のどれかが 0 でない。EC-Lab は 0 にする。Ns 0 は休止（`tR`）だけにし、最初の電流段は Ns 1 に置く |
| `GCPL-LOOP-TARGET` | GCPL の `nc cycles` が正で `goto Ns'` が 0。EC-Lab は「Ns' must be > 0」として両方を 0 に戻す |
| `NATIVE-ROWS` | OCV・CA・CP・CV・LSV・PEIS・GEIS（Single sine）・BCD・GCPL・Loop の行ラベルの並びが EC-Lab の保存ファイルと違う。EC-Lab は行をラベルで読むので、綴りの違う行は読まれずに既定値になる（例: CV の `Reverse scan`。正しくは `Reverse Scan`） |
| `VS-REFERENCE` | 手法の `vs.` 行と MB の CV の `ctrl1_val_vs` が空欄、または基準が電位で `Ref, Eoc, Ectrl, Emeas`、電流で `<None>, Ictrl` 以外（MB の CC の空欄と `Ictrl` は `MB-CC-REFERENCE`）。EC-Lab は `Li` を `Eoc`、CC の `Ref` を `<None>`、空欄の CV を `Eoc` にする |
| `PEIS-AMPLITUDE` | PEIS（Single sine）の `Va (mV)` が数値でない |
| `DECIMALS` | MB の `ctrl1_val`〜`ctrl3_val`、MB の制限・記録条件の値、GCPL の `Is` の小数部が4桁以上（末尾の0は数えない）。EC-Lab は3桁に丸める（`0.0785` → `0.079`）。小さい単位で書く（`78.5` uA） |
| `MB-MODE` | MB の `ctrl_type` が CC・CV・CC-CV・Rest・CP・CR・PEIS・GEIS・Loop 以外。CA・OCV・未知の名前は CC になる |
| `MB-SIGN` | MB の CC・CC-CV で `Apply I/C` が `I` の `ctrl1_val` が負。向きは `charge/discharge` で決まり、負の値は正で保存される |
| `MB-DIRECTION` | MB の CC・CC-CV の `charge/discharge` が `Charge`・`Discharge` 以外。`charge`（小文字）や `Plating` は `Discharge` になる |
| `MB-CC-REFERENCE` | MB の CC の `ctrl1_val_vs` が空欄か `Ictrl`。空欄は列によって `<None>` か `Ictrl`（直前の電流に対する相対値）になる。絶対電流は `<None>` と書く |
| `MB-ACTION` | MB 制限の動作が `Next sequence, Goto sequence, Stop` 以外。`End technique` や未知の名前は `Next sequence` になる（`Stop experiment`・`Stop technique` は `Stop`） |
| `MB-LIMIT-TYPE` | MB 制限の種類が `Q`。`\|Q\|` として保存される |
| `MB-COMP` | Time 以外の MB 制限の比較が `<`・`>` 以外。`>=`・`=>` は `<` になり、停止条件が逆になる |
| `MB-LIMIT-UNIT` | MB の制限・記録条件の単位が種類と合わない（Ewe・Ece・Ewe-Ece は `V, mV`、I・\|I\| は電流、\|Q\| は `mA.h` などの電荷）。数値はそのままで単位だけが置き換わる（\|I\| の `V` は `mA`、`mAh` は `mA.h`） |
| `MB-RECORD-TYPE` | MB 記録条件の種類が未知の名前。`Time` になる |
| `MB-TIME-UNIT` | MB の Time 制限の単位が `d, h, mn, s, ms` 以外 |
| `MB-PEIS-FREQ-UNIT` | MB 内 PEIS の周波数の単位が `MHz, kHz, Hz, mHz, uHz` 以外 |

同じ観測から、次の2つはエラーにしています。

- `MB-TIME-COMP`: Time 制限の比較が `>` 以外。EC-Lab は「Only '>' is allowed with time limits」として確定を拒否する。
- `MB-UNIT`（版によらずすべてのファイル）: MB の CC・CC-CV の単位欄が量と合わない（`Apply I/C` が `I` なのに `ctrl1_val_unit` が電流の単位でないなど）。EC-Lab 11.50 は `xA` を数値のまま `mA` にして確定するので、値が1000倍変わる。

### 機種にない値（VMP3・VMP-300）

ヘッダーの `Device :` に従います。EC-Lab 11.50・11.62.9・11.72.4 が読み込み時に置き換えた値で、版に依存しないため BT-Lab のファイルにも適用します。VMP-300 の EIS 周波数の上限だけは版で違い、11.50・11.62 のファイルに限ります。

| コード | 対象 | VMP3 | VMP-300 |
| --- | --- | --- | --- |
| `EIS-FREQ-MAX` | PEIS・GEIS の `fi`・`ff`、MB 内 PEIS の開始・終了周波数 | 1 MHz を超える値。EC-Lab は確認を出して 1 MHz にする | 7 MHz を超える値（11.50・11.62 のファイルのみ）。EC-Lab 11.50・11.62.9 は 7 MHz にし、11.72.4 は 10 MHz も保持した |
| `DEVICE-BANDWIDTH` | 全手法の `Bandwidth` | 7 を超える値。7 になる | 9 を超える値。9 になる |
| `DEVICE-I-RANGE` | 全手法の `I Range` | `100 nA`・`10 nA`（`10 mA` になる）と、選択肢名 `Auto, 1 A, 100 mA, 10 mA, 1 mA, 100 uA, 10 uA, 1 uA` 以外 | 選択肢名（VMP3 の名前と `100 nA, 10 nA`）以外。`100 µA` は `10 mA` になる。正しくは `100 uA` |

周波数は単位を換算して比べるので、VMP3 の `1001.000 kHz` も警告します（EC-Lab は MHz 単位の値だけを 1 MHz に直し、この値はそのまま保存しました）。VMP-300 の `100 nA`・`10 nA` は、アナログフィルター（`Ewe,I filtering`）が `<None>` だと EC-Lab が確定を拒否しますが、この条件は検査しません。

### 検査していない部分（COVERAGE-*）

ファイルとしては正しい可能性があるため、エラーにはせずに未検査の範囲を示します。

| コード | 対象 |
| --- | --- |
| `COVERAGE-TECHNIQUE` | 手法の表にない手法名。共通の構造だけを検査する。名前は完全一致で判定するので、GCPL2 などの派生手法もここに入る |
| `COVERAGE-MB-MODE` | MB の `ctrl_type` が CP・CR・GEIS、または 11.50・11.62・11.72 以外のファイルで CC・CV・CC-CV・PEIS・Loop・Rest 以外。その列の制御値は検査しない（制限と記録条件は検査する） |
| `COVERAGE-MB-LIMIT` | 11.50・11.62・11.72 のファイルで、MB 制限の種類が `Time, Ewe, Ece, Ewe-Ece, I, \|I\|, \|Q\|, Power`・`Q` 以外。EC-Lab 11.72.4 は未知の種類を Time にした |
| `COVERAGE-MB-RECORD` | 11.50・11.62・11.72 のファイルで、MB 記録条件の種類が `Time`・`Ewe` 以外の既知の種類（`I` など）。未知の名前は `MB-RECORD-TYPE` |
| `COVERAGE-LAYOUT` | GCPL と MB の行の並び。BT-Lab、バージョンのない EC-Lab、11.50・11.62・11.72 以外の EC-Lab のファイルでは検査しない |

### 根拠

警告とエラーの規則は、Windows 版 EC-Lab の仮想 VMP3・VMP-300 にファイルを読み込ませ、確定の成否と再保存した値を比べて決めました。手順は [OLECOM MODE 操作マニュアル](skills/biologic-mps/references/ec-lab-ole-com.md)、結果は[データセットと検証条件](dataset/README.md)にあります。

- 3つの版すべてで確認: `GCPL-NS0`、`MB-TIME-UNIT`、`MB-PEIS-FREQ-UNIT`、`PEIS-AMPLITUDE`、空欄の CV の `vs.` が `Eoc` になること、機種の上限
- 11.50 と 11.72.4 で確認し、11.62 も同じと仮定: `GCPL-LOOP-TARGET`、`NATIVE-ROWS`、`VS-REFERENCE`、`MB-MODE`、`MB-SIGN`、`MB-CC-REFERENCE`、`MB-ACTION`、`MB-LIMIT-TYPE`、`MB-LIMIT-UNIT`、`MB-RECORD-TYPE`、`MB-TIME-COMP`
- 11.50 で確認し、11.62・11.72 も同じと仮定: `DECIMALS`、`MB-COMP`、`MB-DIRECTION`、`MB-UNIT` の `xA`

ラベル付きの変異81件では、3つの版で確定の成否と保存値がすべて一致しました。回帰テストの合成 MPS 13件（単独手法12件と13手法の連結例）は、11.62.9 と 11.72.4 の VMP-300・VMP3、11.50 の VMP3（MB の `lim1_Qprev_pct` 行を除いた版）で確定されました。11.50 の VMP-300 では確かめていません。

## MPS 作成スキル（AI エージェント向け）

```sh
npx skills add ks250206/mps-lint --skill biologic-mps
```

[biologic-mps](skills/biologic-mps/SKILL.md) は、AI エージェントが実験の手順から MPS を書き、mps-lint で検査するためのスキルです。生成用の Python スクリプトと[6手法を連結する設定例](skills/biologic-mps/examples/linked-cccv-peis.json)が入っています。mps-lint 本体は[インストール](#インストール)の手順で別に入れてください。

生成例: [VMP3・EC-Lab 11.50 用](output/OCV_PEIS_BCD_GCPL_MB_LOOP_VMP3_11p50.mps)、[VMP-300・EC-Lab 11.62 用](output/OCV_PEIS_BCD_GCPL_MB_LOOP_VMP300_11p62.mps)。どちらも OCV → PEIS → BCD → GCPL → MB → Loop の順で、MB 内は CC-CV → PEIS、Loop は MB に1回戻ります。

## 開発

### ビルドとテスト

```sh
lake build && lake test                                  # Lean 版: .lake/build/bin/mps-lint
cargo build --release --manifest-path rust/Cargo.toml    # Rust 版: rust/target/release/mps-lint
cargo test --manifest-path rust/Cargo.toml
python3 dataset/test_mutants.py
python3 scripts/parity.py                                # 2つの実装の出力を比べる
```

Rust 版は外部依存のないクレートで、リリースビルドは約 360 KB の単体バイナリです（macOS arm64。Lean 版は約 4 MB）。

### Lean 版と Rust 版の一致

どちらかを基準にするのではなく、規則を変えるときは両方を同じように変えます。`scripts/parity.py` は両方をビルドし、同じ引数と作業ディレクトリで起動して、標準出力・標準エラー・終了コードを比べます。一致しなければ差分を表示して終了コード `1` を返し、最後にどの入力でも出なかった診断コードを表示します。CI は main への push と pull request ごとに、リポジトリ内の入力すべてでこの確認を実行します。

入力は、リポジトリ内の `.mps`（各オプションの組み合わせ）、[データセット](dataset/README.md)の変異とラベル付き変異（機種と BT-Lab への書き換え、バージョン行の削除を含む）、CLI の異常系（不正なオプション、読めないファイル、UTF-8 でない名前など）、手作りの境界値、乱数で編集したファイルです。主なオプション: `--no-build`（既存のビルドを使う）、`--fuzz N`（乱数入力の数、既定 3000）、`--seed`、`--extra GLOB`（リポジトリ外のファイルを追加）、`--keep DIR`（入力を保存）、`--lean`・`--rust`（比べるバイナリ）。

### ライブラリとして使う

Lean の `MpsLint.parse` はバイト列から行番号付きの手法・パラメーター行・セルを取り出し、`MpsLint.lint` はエラーと警告を区別した診断の配列を返します。`Diagnostic.severity` の既定値は `.error`、`Document.software` の既定値は `.ecLab` です。Rust ではクレート `mps_lint` の `parse`（バイト列と `--assume-ec-lab` 相当の版）と `lint` が同じ役割です。

### ソース構成

| 内容 | Lean（`MpsLint/`） | Rust（`rust/src/`） |
| --- | --- | --- |
| 行・セル・手法・診断の型と、設定ファイルの読み取り | `Model.lean`・`Parser.lean` | `model.rs`・`parser.rs` |
| 必須値・数値・時間の検査、シーケンス表の形と参照先 | `Rules/Fields.lean`・`Rules/Sequences.lean` | `rules/fields.rs`・`rules/sequences.rs` |
| 手法をまたぐ Loop と Wait の参照 | `Rules/Linked.lean` | `rules/linked.rs` |
| EC-Lab 11.50・11.62・11.72 の行の並びと `vs.` 行の基準 | `Rules/EcLabLayout.lean`・`Rules/NativeRows.lean` | `rules/ec_lab_layout.rs`・`rules/native_rows.rs` |
| 機種の上限 | `Rules/Device.lean` | `rules/device.rs` |
| MG・MP、MB、CCCV の制御と条件 | `Rules/ModularControl.lean`・`Rules/ModuloBat.lean`・`Rules/Cccv.lean` | `rules/modular_control.rs`・`rules/modulo_bat.rs`・`rules/cccv.rs` |
| OCV・CV・EIS などの手法別の検査 | `Rules/Standard.lean` | `rules/standard.rs` |
| 規則の適用と診断の集約、CLI | `Lint.lean`、リポジトリ直下の `Main.lean` | `lint.rs`・`main.rs` |
| Lean の文字列・数値処理の再現（`_` 区切りの数、ASCII の大文字小文字、厳密な UTF-8 判定） | — | `text.rs` |
| テスト | `MpsLintTests/` | `rust/tests/` |

## バージョニング

リリースは [Semantic Versioning 2.0.0](https://semver.org/lang/ja/) に従います。`rust/Cargo.toml` の `version` と一致するタグ `vX.Y.Z`（プレリリースは `v0.2.0-rc.1` のように `-` 以降を付ける）を push すると、[リリース用ワークフロー](.github/workflows/release.yml)が3環境のバイナリと `SHA256SUMS.txt` を公開します。タグが SemVer の形でないか `Cargo.toml` と一致しなければ公開しません。

## ライセンス

[MIT License](LICENSE)
