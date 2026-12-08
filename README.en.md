# mps-lint

[![CI](https://github.com/ks250206/mps-lint/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ks250206/mps-lint/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/ks250206/mps-lint)](https://github.com/ks250206/mps-lint/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/ks250206/mps-lint/total)](https://github.com/ks250206/mps-lint/releases)
[![License](https://img.shields.io/github/license/ks250206/mps-lint)](LICENSE)

English | [日本語](README.md)

A CLI that checks Bio-Logic EC-Lab and BT-Lab experiment settings files (`.mps`). Without connecting to an instrument or to EC-Lab, it finds two kinds of problems:

- **Errors**: settings EC-Lab refuses to load, broken structure (column counts that do not match, references to techniques or steps that do not exist, and so on), and values that cannot be read as numbers or units
- **Warnings**: settings EC-Lab replaces with other values when it loads the file, and parts that are not checked

The same checks are implemented in Lean 4 and in Rust. For the same input the two implementations give byte-identical output and the same exit code, and CI confirms this on every change. The prebuilt release binaries are the Rust build.

## Install

Download the one archive for your platform from the [latest release](https://github.com/ks250206/mps-lint/releases/latest) and extract it. It contains `mps-lint` (`mps-lint.exe` on Windows), `README.md`, `README.en.md` and `LICENSE`. Nothing else is needed to run it.

| Platform | Archive |
| --- | --- |
| macOS (Apple Silicon) | `mps-lint-vX.Y.Z-aarch64-apple-darwin.tar.gz` |
| Windows (x64) | `mps-lint-vX.Y.Z-x86_64-pc-windows-msvc.zip` |
| Linux (x64, statically linked) | `mps-lint-vX.Y.Z-x86_64-unknown-linux-musl.tar.gz` |

```sh
gh release download --repo ks250206/mps-lint --pattern '*-aarch64-apple-darwin.tar.gz' --pattern SHA256SUMS.txt
tar -xzf mps-lint-v*-aarch64-apple-darwin.tar.gz
./mps-lint-v*-aarch64-apple-darwin/mps-lint experiment.mps
```

The binaries are not code-signed.

- On macOS, Gatekeeper blocks a binary downloaded with a web browser. After extracting it, run `xattr -d com.apple.quarantine ./mps-lint` (not needed for a download made with `curl` or `gh release download`).
- On Windows, SmartScreen may show a warning. Choose "More info" → "Run anyway" to start it.

You can verify a download against the hashes in `SHA256SUMS.txt` and against the build provenance attestation of the release workflow. In Windows PowerShell, compare the value of `Get-FileHash <file> -Algorithm SHA256` with `SHA256SUMS.txt`.

```sh
shasum -a 256 -c SHA256SUMS.txt --ignore-missing   # Linux: sha256sum -c SHA256SUMS.txt --ignore-missing
gh attestation verify mps-lint-v0.1.0-aarch64-apple-darwin.tar.gz -R ks250206/mps-lint
```

To build from source, see [Development](#development).

## Usage

```sh
mps-lint experiment.mps                  # check a file (several files are fine)
mps-lint --summary experiment.mps        # also show the techniques and steps
mps-lint --strict experiment.mps         # treat warnings as failures too
mps-lint --assume-ec-lab=11.50 old.mps   # check a file without a version line as an EC-Lab 11.50 file
```

Diagnostics go to standard error in the form `file:line: [warning:] code: reason`. Line numbers start at 1. In a warning about a value EC-Lab replaces, the reason says what EC-Lab does and how to write the value instead.

```text
example.mps:27: warning: MB-DIRECTION: EC-Lab 11.62 saves charge/discharge 'charge' at Ns 0 as Discharge; write Charge or Discharge
example.mps:46: MB-TIME-COMP: EC-Lab 11.62 rejects comparison '>=' on a Time limit at Ns 0: only '>' is allowed with time limits
```

| Option | Meaning |
| --- | --- |
| `--summary` | Print the order of the techniques, the number of columns in each sequence table and the control mode of each Modulo Bat step to standard output |
| `--strict` | Make the exit code `1` when there are warnings |
| `--assume-ec-lab=11.50` (`11.62`, `11.72`) | When the file has no version line, check the row order and the replaced values of that release. A version in the file takes precedence |
| `--` | Treat all following arguments as file names |
| `-h`, `--help` | Print the usage to standard output and exit |

The exit code is `0` without errors (also when there are only warnings), `1` with errors, and `2` when an argument is invalid or a file cannot be read.

## Scope

- **Files**: the first line is `EC-LAB SETTING FILE` or `BT-LAB SETTING FILE`. CRLF and LF, with or without a UTF-8 BOM. A field that is not valid UTF-8 is read one byte per character, so a Latin-1 `µ` does not shift the columns. Japanese text encodings are not detected.
- **EC-Lab release**: read from `EC-LAB for windows v…` in the header. In 11.50, 11.62 and 11.72 files the row order and the settings EC-Lab replaces are checked as well. For other releases, BT-Lab and files without a version line, the row order of GCPL and MB is not checked and `COVERAGE-LAYOUT` is reported.
- **Instrument**: when `Device :` in the header is `VMP3` or `VMP-300`, values the instrument does not have are warned about.
- **Techniques**: the techniques in the table below are checked down to their values. Techniques, rows and control modes not in the table are still read and get the common structure checks; `COVERAGE-*` warnings show what was not checked.
- **Not checked**: whether the experiment makes sense (whether it is safe for the cell or the instrument, whether the values are what was asked for), and settings EC-Lab accepted as they were (such as a current above a fixed `I Range`: EC-Lab 11.72.4 loaded a 2 mA step on the `1 mA` range without a note).

| Technique | Checks |
| --- | --- |
| Common | First line, number of techniques and technique numbers, technique names, the column numbers of the sequence table (`Ns`) and the number of columns in each row |
| Loop (between techniques) | Whether `goto Ne` points to an earlier technique and `nt times` is a nonnegative integer. In 11.50, 11.62 and 11.72, `+12` is read as technique 12 |
| Modulo Bat (MB) | The control mode and values of each step (CC, CV, CC-CV, PEIS, Loop, Rest), limits and records (count 0–3, type, value and unit, action; the comparison only in 11.50, 11.62 and 11.72 files), whether a Time limit is positive, and the targets of Loop and `Goto sequence` inside the MB |
| Modular Galvano (MG), Modular Potentio (MP) | `Mode` of each column (0–2) and the time, set value and sweep of that mode, repeat targets, `I Range` and `Bandwidth` |
| GCPL, CA, CP | Step durations and repeat targets. In GCPL, `EM (V)` must be a number and `EL (V)` a number or `pass`. The end marker `9999` is accepted |
| PEIS, GEIS | Whether the start and end frequencies are positive with a Hz unit, and repeat targets |
| CCCV cycling | Type, number and comparison of the conditions (up to 4) of Apply, Hold, Rest and the global limits, and return targets |
| Battery Capacity Determination (BCD), Open Circuit Voltage (OCV) | BCD `t1`, `EM1` and `EM2`, and the current and direction of both stages (a signed current when set directly, a positive factor when based on capacity). OCV rest time `tR` |
| Wait | Wait time (`select = 1`) and the technique it starts from |
| Tafel Plot, CV, LSV | Whether the scan rate is a positive number, and the unit field |
| External Application | Application name |

Target numbers are checked as technique numbers (Loop `goto Ne`) or sequence numbers (`Ns` inside an MB), never mixed. MB limits and records are checked only as far as `lim_nb` and `rec_nb` enable them. When an MB, MG or MP has no `Ns` row and a single column, that column is checked as `Ns 0` (several columns without an `Ns` row give the errors `MB-NS` and `MOD-NS`).

## Warnings

For an error, fix what its reason says. Warnings come in three kinds.

### Values EC-Lab replaces (11.50, 11.62, 11.72)

EC-Lab loads these files but saves other values. Write the value as the warning says and it is kept.

| Code | Setting and what EC-Lab does |
| --- | --- |
| `GCPL-NS0` | At GCPL Ns 0, one of `Is`, `t1`, `dE1`, `dt1`, `EM`, `tM`, `Im`, `dI/dt`, `dq`, `dtq`, `dQM`, `dxM` is not 0. EC-Lab sets it to 0. Make Ns 0 a rest (`tR`) only and put the first current step at Ns 1 |
| `GCPL-LOOP-TARGET` | GCPL `nc cycles` is positive and `goto Ns'` is 0. EC-Lab says "Ns' must be > 0" and sets both back to 0 |
| `NATIVE-ROWS` | The row labels of OCV, CA, CP, CV, LSV, PEIS, GEIS (Single sine), BCD, GCPL or Loop differ from a file EC-Lab saved. EC-Lab reads rows by label, so a row spelled differently is not read and gets its default (for example CV `Reverse scan`; the label is `Reverse Scan`) |
| `VS-REFERENCE` | A technique's `vs.` row or the `ctrl1_val_vs` of an MB CV is blank, or the reference is not `Ref, Eoc, Ectrl, Emeas` for a potential or `<None>, Ictrl` for a current (a blank or `Ictrl` in an MB CC is `MB-CC-REFERENCE`). EC-Lab turns `Li` into `Eoc`, `Ref` in a CC into `<None>`, and a blank CV into `Eoc` |
| `PEIS-AMPLITUDE` | `Va (mV)` of a PEIS (Single sine) is not a number |
| `DECIMALS` | MB `ctrl1_val` to `ctrl3_val`, the values of MB limits and records, or GCPL `Is` have four or more decimals (trailing zeros not counted). EC-Lab rounds them to three (`0.0785` → `0.079`). Write them in a smaller unit (`78.5` uA) |
| `MB-MODE` | An MB `ctrl_type` other than CC, CV, CC-CV, Rest, CP, CR, PEIS, GEIS or Loop. CA, OCV and unknown names become CC |
| `MB-SIGN` | In an MB CC or CC-CV with `Apply I/C` set to `I`, `ctrl1_val` is negative. The direction comes from `charge/discharge`, and the negative value is saved as positive |
| `MB-DIRECTION` | MB CC or CC-CV `charge/discharge` other than `Charge` or `Discharge`. `charge` (lower case) and `Plating` become `Discharge` |
| `MB-CC-REFERENCE` | The `ctrl1_val_vs` of an MB CC is blank or `Ictrl`. Depending on the column, a blank becomes `<None>` or `Ictrl` (relative to the previous current). Write `<None>` for an absolute current |
| `MB-ACTION` | An MB limit action other than `Next sequence, Goto sequence, Stop`. `End technique` and unknown names become `Next sequence` (`Stop experiment` and `Stop technique` become `Stop`) |
| `MB-LIMIT-TYPE` | An MB limit type `Q`. It is saved as `\|Q\|` |
| `MB-COMP` | The comparison of an MB limit other than Time is not `<` or `>`. `>=` and `=>` become `<`, which reverses the stop condition |
| `MB-LIMIT-UNIT` | The unit of an MB limit or record does not fit its type (Ewe, Ece and Ewe-Ece take `V, mV`, I and \|I\| a current, \|Q\| a charge such as `mA.h`). The number is kept and only the unit is replaced (`V` on \|I\| becomes `mA`, `mAh` becomes `mA.h`) |
| `MB-RECORD-TYPE` | An unknown MB record type. It becomes `Time` |
| `MB-TIME-UNIT` | The unit of an MB Time limit is not one of `d, h, mn, s, ms` |
| `MB-PEIS-FREQ-UNIT` | The frequency unit of a PEIS inside an MB is not one of `MHz, kHz, Hz, mHz, uHz` |

From the same observations, these two are errors:

- `MB-TIME-COMP`: the comparison of a Time limit is not `>`. EC-Lab refuses to accept the settings with "Only '>' is allowed with time limits".
- `MB-UNIT` (in every file, whatever the release): a unit field of an MB CC or CC-CV does not fit its quantity (for example `ctrl1_val_unit` is not a current unit although `Apply I/C` is `I`). EC-Lab 11.50 accepts `xA` as `mA` and keeps the number, so the value changes by a factor of 1000.

### Values the instrument does not have (VMP3, VMP-300)

These follow `Device :` in the header. They are values EC-Lab 11.50, 11.62.9 and 11.72.4 replaced when loading the file. They do not depend on the release, so they apply to BT-Lab files too. Only the EIS frequency ceiling of the VMP-300 differs by release, and it applies to 11.50 and 11.62 files only.

| Code | Settings | VMP3 | VMP-300 |
| --- | --- | --- | --- |
| `EIS-FREQ-MAX` | PEIS and GEIS `fi` and `ff`, start and end frequency of a PEIS inside an MB | Above 1 MHz. EC-Lab asks and sets 1 MHz | Above 7 MHz (11.50 and 11.62 files only). EC-Lab 11.50 and 11.62.9 set 7 MHz; 11.72.4 kept even 10 MHz |
| `DEVICE-BANDWIDTH` | `Bandwidth` of every technique | Above 7. It becomes 7 | Above 9. It becomes 9 |
| `DEVICE-I-RANGE` | `I Range` of every technique | `100 nA` and `10 nA` (they become `10 mA`), and names other than `Auto, 1 A, 100 mA, 10 mA, 1 mA, 100 uA, 10 uA, 1 uA` | Names other than the choices (the VMP3 names and `100 nA, 10 nA`). `100 µA` becomes `10 mA`; write `100 uA` |

Frequencies are compared after converting their units, so `1001.000 kHz` is warned about on a VMP3 as well (EC-Lab corrected only values in MHz to 1 MHz and saved this one as it was). On a VMP-300, EC-Lab refuses `100 nA` and `10 nA` when the analog filter (`Ewe,I filtering`) is `<None>`; this condition is not checked.

### Parts that are not checked (COVERAGE-*)

The file may still be correct, so these are not errors; they show what was not checked.

| Code | Settings |
| --- | --- |
| `COVERAGE-TECHNIQUE` | A technique name not in the technique table. Only the common structure is checked. Names must match exactly, so variants such as GCPL2 land here too |
| `COVERAGE-MB-MODE` | An MB `ctrl_type` of CP, CR or GEIS, or, in files other than 11.50, 11.62 and 11.72, anything other than CC, CV, CC-CV, PEIS, Loop or Rest. The control values of that column are not checked (its limits and records are) |
| `COVERAGE-MB-LIMIT` | In 11.50, 11.62 and 11.72 files, an MB limit type other than `Time, Ewe, Ece, Ewe-Ece, I, \|I\|, \|Q\|, Power` and `Q`. EC-Lab 11.72.4 turned unknown types into Time |
| `COVERAGE-MB-RECORD` | In 11.50, 11.62 and 11.72 files, an MB record type that is a known type other than `Time` and `Ewe` (such as `I`). Unknown names are `MB-RECORD-TYPE` |
| `COVERAGE-LAYOUT` | The row order of GCPL and MB. It is not checked in BT-Lab files, EC-Lab files without a version, or EC-Lab releases other than 11.50, 11.62 and 11.72 |

### Evidence

The warning and error rules come from loading files into virtual VMP3 and VMP-300 channels of Windows EC-Lab and comparing whether the settings were accepted and the values it saved again. The procedure is in the [OLECOM MODE operating guide](skills/biologic-mps/references/ec-lab-ole-com.md) and the results are in [the dataset and its test conditions](dataset/README.md) (both in Japanese).

- Confirmed in all three releases: `GCPL-NS0`, `MB-TIME-UNIT`, `MB-PEIS-FREQ-UNIT`, `PEIS-AMPLITUDE`, a blank CV `vs.` becoming `Eoc`, and the instrument limits
- Confirmed in 11.50 and 11.72.4, assumed for 11.62: `GCPL-LOOP-TARGET`, `NATIVE-ROWS`, `VS-REFERENCE`, `MB-MODE`, `MB-SIGN`, `MB-CC-REFERENCE`, `MB-ACTION`, `MB-LIMIT-TYPE`, `MB-LIMIT-UNIT`, `MB-RECORD-TYPE`, `MB-TIME-COMP`
- Confirmed in 11.50, assumed for 11.62 and 11.72: `DECIMALS`, `MB-COMP`, `MB-DIRECTION`, `xA` in `MB-UNIT`

For the 81 labeled mutants, whether each was accepted and the saved values all matched across the three releases. The 13 synthetic MPS files of the regression tests (12 single techniques and one file linking 13 techniques) were accepted on VMP-300 and VMP3 in 11.62.9 and 11.72.4, and on VMP3 in 11.50 (in a version without the MB `lim1_Qprev_pct` rows). They have not been tried on a VMP-300 in 11.50.

## MPS authoring skill (for AI agents)

```sh
npx skills add ks250206/mps-lint --skill biologic-mps
```

[biologic-mps](skills/biologic-mps/SKILL.md) is a skill for AI agents that write an MPS from an experimental procedure and check it with mps-lint. It includes a Python generator script and [an example that links six techniques](skills/biologic-mps/examples/linked-cccv-peis.json). Install mps-lint itself separately as described in [Install](#install).

Generated examples: [for VMP3 and EC-Lab 11.50](output/OCV_PEIS_BCD_GCPL_MB_LOOP_VMP3_11p50.mps) and [for VMP-300 and EC-Lab 11.62](output/OCV_PEIS_BCD_GCPL_MB_LOOP_VMP300_11p62.mps). Both run OCV → PEIS → BCD → GCPL → MB → Loop; the MB runs CC-CV → PEIS, and the Loop goes back to the MB once.

## Development

### Build and test

```sh
lake build && lake test                                  # Lean: .lake/build/bin/mps-lint
cargo build --release --manifest-path rust/Cargo.toml    # Rust: rust/target/release/mps-lint
cargo test --manifest-path rust/Cargo.toml
python3 dataset/test_mutants.py
python3 scripts/parity.py                                # compare the output of the two implementations
```

The Rust crate has no external dependencies, and its release build is a standalone binary of about 360 KB (macOS arm64; the Lean build is about 4 MB).

### Keeping Lean and Rust identical

Neither implementation is the reference: when a rule changes, change both the same way. `scripts/parity.py` builds both, runs them with the same arguments and working directory, and compares standard output, standard error and the exit code. On a mismatch it prints a diff and exits with `1`, and at the end it lists the diagnostic codes no input produced. CI runs this check on every input in the repository for each push to main and each pull request.

The inputs are the `.mps` files in the repository (with each combination of options), the mutants and labeled mutants of the [dataset](dataset/README.md) (including versions rewritten for the other instrument and for BT-Lab, and versions without the version line), CLI failure cases (invalid options, unreadable files, names that are not UTF-8, and so on), hand-written edge cases, and randomly edited files. Main options: `--no-build` (use the existing builds), `--fuzz N` (number of random inputs, default 3000), `--seed`, `--extra GLOB` (add files outside the repository), `--keep DIR` (keep the inputs), `--lean` and `--rust` (the binaries to compare).

### Using it as a library

In Lean, `MpsLint.parse` reads techniques, parameter rows and cells with their line numbers from bytes, and `MpsLint.lint` returns an array of diagnostics that tells errors from warnings. `Diagnostic.severity` defaults to `.error` and `Document.software` to `.ecLab`. In Rust, `parse` (bytes and the release of `--assume-ec-lab`) and `lint` of the crate `mps_lint` do the same.

### Source layout

| Content | Lean (`MpsLint/`) | Rust (`rust/src/`) |
| --- | --- | --- |
| Types for rows, cells, techniques and diagnostics, and reading a settings file | `Model.lean`, `Parser.lean` | `model.rs`, `parser.rs` |
| Required, numeric and time values; shape and targets of sequence tables | `Rules/Fields.lean`, `Rules/Sequences.lean` | `rules/fields.rs`, `rules/sequences.rs` |
| Loop and Wait references across techniques | `Rules/Linked.lean` | `rules/linked.rs` |
| Row order and `vs.` references of EC-Lab 11.50, 11.62 and 11.72 | `Rules/EcLabLayout.lean`, `Rules/NativeRows.lean` | `rules/ec_lab_layout.rs`, `rules/native_rows.rs` |
| Instrument limits | `Rules/Device.lean` | `rules/device.rs` |
| Controls and conditions of MG and MP, MB, and CCCV | `Rules/ModularControl.lean`, `Rules/ModuloBat.lean`, `Rules/Cccv.lean` | `rules/modular_control.rs`, `rules/modulo_bat.rs`, `rules/cccv.rs` |
| Checks per technique, such as OCV, CV and EIS | `Rules/Standard.lean` | `rules/standard.rs` |
| Applying the rules, collecting diagnostics, CLI | `Lint.lean`, `Main.lean` in the repository root | `lint.rs`, `main.rs` |
| Lean's string and number handling (numbers with `_` separators, ASCII-only case, strict UTF-8 checks) | — | `text.rs` |
| Tests | `MpsLintTests/` | `rust/tests/` |

## Versioning

Releases follow [Semantic Versioning 2.0.0](https://semver.org/). Pushing a tag `vX.Y.Z` that matches `version` in `rust/Cargo.toml` (for a pre-release, add a `-` part as in `v0.2.0-rc.1`) makes the [release workflow](.github/workflows/release.yml) publish the binaries for the three platforms and `SHA256SUMS.txt`. Nothing is published if the tag is not in SemVer form or does not match `Cargo.toml`.

## License

[MIT License](LICENSE)
