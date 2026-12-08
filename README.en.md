# mps-lint

[![CI](https://github.com/ks250206/mps-lint/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ks250206/mps-lint/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/ks250206/mps-lint)](https://github.com/ks250206/mps-lint/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/ks250206/mps-lint/total)](https://github.com/ks250206/mps-lint/releases)
[![License](https://img.shields.io/github/license/ks250206/mps-lint)](LICENSE)

English | [日本語](README.md)

A Lean 4 CLI that reads Bio-Logic EC-Lab and BT-Lab experiment settings files (`.mps`) and checks their syntax and the consistency between techniques and between steps. No instrument connection is needed.

```sh
lake build
.lake/build/bin/mps-lint experiment.mps
.lake/build/bin/mps-lint --summary experiment.mps another.mps
.lake/build/bin/mps-lint --strict experiment.mps
lake test
```

By default only diagnostics are printed, to standard error. Each diagnostic has the file name, the 1-based line number, a diagnostic code and the reason. Warnings about what is checked and about values EC-Lab corrects automatically have `warning:` before the code. `--summary` prints the order of the techniques, the number of columns in each sequence table and the control mode of each Modulo Bat step to standard output. The exit code is `0` on success, `1` when there are error diagnostics, and `2` for argument or read errors. Warnings alone give `0`; with `--strict` they give `1` as well. When several files are given, all of them are processed.

## Installation

Prebuilt binaries of the Rust version are on the [GitHub releases page](https://github.com/ks250206/mps-lint/releases/latest). Download and extract the one archive for your platform. It contains `mps-lint` (`mps-lint.exe` on Windows), `README.md` and `LICENSE`. No Lean or Rust toolchain is needed.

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

- On macOS, Gatekeeper blocks a binary downloaded with a web browser. After extracting it, remove the quarantine attribute with `xattr -d com.apple.quarantine ./mps-lint`. A download made with `curl` or `gh release download` has no such attribute, so this step is not needed.
- On Windows, SmartScreen may show a warning. Choose "More info" → "Run anyway" to start it.

To verify a download, check the archive against `SHA256SUMS.txt` and against the build provenance attestation that the release workflow attaches:

```sh
shasum -a 256 -c SHA256SUMS.txt --ignore-missing   # Linux: sha256sum -c SHA256SUMS.txt --ignore-missing
gh attestation verify mps-lint-v0.1.0-aarch64-apple-darwin.tar.gz -R ks250206/mps-lint
```

In Windows PowerShell, compare the value of `Get-FileHash mps-lint-v0.1.0-x86_64-pc-windows-msvc.zip -Algorithm SHA256` with `SHA256SUMS.txt`.

## Rust version (standalone binary)

[`rust/`](rust/) holds a crate that ports the same checks to Rust. It has no external dependencies, and the release build is a standalone binary of about 360 KB (the Lean build is about 4 MB; macOS arm64 with `opt-level = "s"`, LTO, `codegen-units = 1`, `strip` and `panic = "abort"`). The Lean version is the reference: the Rust version keeps the diagnostic text, order and line numbers, the split between standard output and standard error, and the exit codes identical byte for byte.

```sh
cargo build --release --manifest-path rust/Cargo.toml
rust/target/release/mps-lint experiment.mps
rust/target/release/mps-lint --summary --assume-ec-lab=11.50 experiment.mps
cargo test --manifest-path rust/Cargo.toml
```

Options and output are the same as in the Lean version. The binary can also be passed as is to `--linter` of `dataset/mutants.py` and `dataset/mutation_pilot.py score`. `cargo test` contains the regression tests ported from `MpsLintTests/` and tests of the CLI's output streams and exit codes.

### Parity with the Lean version

```sh
python3 scripts/parity.py
```

The script runs `lake build` and `cargo build --release`, starts both binaries with the same arguments and working directory, and compares standard output, standard error and the exit code.

| Group | Inputs |
| --- | --- |
| `repo` | Every `.mps` in the repository, with no option, `--strict`, `--summary`, each `--assume-ec-lab`, and combinations of these |
| `mutants` | Every mutant of `dataset/catalog/*.jsonl` (written by `mutants.py materialize`): as is, with `--summary --strict`, with the device swapped (VMP-300 and VMP3), without the version line (alone, with `--assume-ec-lab=11.50` and with `--assume-ec-lab=11.72`), as BT-Lab, and in batches of 300 |
| `labels` | The labeled mutants of `dataset/labels/*.jsonl` (including those of the 11.50 seed files), with the same combinations as `mutants` |
| `extra` | `.mps` files outside the repository given with `--extra` (read in place, not copied), with each option combination and the same variants as `mutants` |
| `cli` | `--help`, invalid options, missing files, a directory, no read permission, a symbolic link loop, a name that is too long, a name that is not UTF-8, and more |
| `edge` | Hand-made inputs: an empty file, a BOM only, invalid UTF-8, no header, CR line endings, damaged tables, huge numbers, numbers with `_` separators, VMP-300 EIS frequencies around 7 MHz, and more |
| `fuzz` | Random edits of the repository's `.mps` files (3000 by default, fixed by `--seed`) |

Any mismatching case is shown with a diff, and the script exits with 1. At the end it lists the diagnostic codes in the Lean rules that no input produced. When you change a Lean rule, run this check and update the Rust side to match. [CI](.github/workflows/ci.yml) runs this check on every input in the repository for each push to main and each pull request. `--no-build` uses the existing builds; `--fuzz N` sets the number of random inputs, `--keep DIR` where the inputs are kept, `--lean` and `--rust` the binaries to compare, and `--extra` additional files or globs (for example `--extra '/path/to/case-*/*.mps'`).

## MPS authoring skill

```sh
npx skills add ks250206/mps-lint --skill biologic-mps
```

[biologic-mps](skills/biologic-mps/SKILL.md) contains a Python script that generates an MPS from an ordered configuration and checks it with this CLI, and [an example configuration that links six techniques](skills/biologic-mps/examples/linked-cccv-peis.json). Build the CLI separately with `lake build`.

Pre-generated linked examples are available [for VMP3 and EC-Lab 11.50](output/OCV_PEIS_BCD_GCPL_MB_LOOP_VMP3_11p50.mps) and [for VMP-300 and the EC-Lab 11.62 series](output/OCV_PEIS_BCD_GCPL_MB_LOOP_VMP300_11p62.mps). Both run OCV → PEIS → BCD → GCPL → MB → Loop; inside the MB, CC-CV → PEIS, and the Loop returns once to the MB of technique 5.

## Checks

The regression tests use 13 synthetic MPS files that a virtual VMP-300 in EC-Lab 11.62.9 was seen to load: 12 single techniques and a linked example of 13 techniques that includes a Loop. EC-Lab 11.72.4 also accepted all 13, and its re-saved linked example was identical to the one from 11.62.9 apart from the version line and the file path. Virtual VMP3 channels in 11.72.4 and 11.62.9 also accepted all 13 and saved the technique sections with the same content as the VMP-300. A virtual VMP3 in EC-Lab 11.50 accepted the 13 files with the version line and device rewritten and the MB `lim1_Qprev_pct` row removed. [Dataset and test conditions](dataset/README.md)

The procedure for loading an MPS into EC-Lab from Python, checking whether it is accepted and comparing the saved values is described in the [OLECOM MODE manual](skills/biologic-mps/references/ec-lab-ole-com.md).

| Target | Checks |
| --- | --- |
| Common structure | Leading identifier, declared technique count, technique numbers from 1, technique names. Sequence tables: `Ns` from 0 and the number of columns in each row |
| Loop of linked techniques | Whether `goto Ne` refers to a preceding technique and `nt times` is a nonnegative integer |
| Modulo Bat | The control mode of each column, duplicate row labels, and whether `lim_nb` and `rec_nb` are each 0 to 3. The types and actions of active limits and the types of record conditions. For Time, Ewe and I, the value and unit cells too |
| Branches inside an MB | Whether a Loop's `ctrl_seq` points to an earlier sequence in the same MB and its repeat count is a nonnegative integer. An active `Goto sequence` must target a sequence that exists in the same MB |
| MB times and saved layout | An active Time limit needs a positive time. For the EC-Lab 11.50, 11.62 and 11.72 series, the row order of the saved limit and record slots is checked as well. In the 11.62 and 11.72 series the limit slots gain rows such as `lim1_Qprev_pct` |
| MB control values | The CC current given directly and the CV set value; the PEIS set value and positive start and end frequencies. For CC-CV: the CC current and unit (a positive factor N for capacity-based currents), the voltage and unit at which it switches to CV, and a nonnegative end current and unit |
| Modular Galvano (MG), Modular Potentio (MP) | Whether each column's `Mode` is 0 to 2, and, by mode, the time, set value, both ends and rate of a sweep, and units. An active repeat must refer to an earlier column. The saved I Range and Bandwidth are compared in each column |
| GCPL, CA, CP | Step times and the targets of active repeats. A normal GCPL needs a number in `EM (V)` and a number or `pass` in `EL (V)`. For the EC-Lab 11.50, 11.62 and 11.72 series the position of the `delta SoC (%)` row is checked too. The end marker `9999` is allowed |
| PEIS, GEIS | Whether the start and end frequencies are positive, their units are Hz-based, and the target of an active repeat exists |
| Wait | The wait time in the time-based form (`select = 1`), and the target when a starting technique is given |
| CCCV cycling | For the active Apply, Hold and Rest of each column and for the global limits: the number of conditions (at most 4), condition types and values, and the comparison cells of limits. A given return target must be the current or an earlier sequence |
| Battery Capacity Determination (BCD), Open Circuit Voltage (OCV) | BCD: `t1`, `EM1`, `EM2` and the current directions of both legs. Following each leg's `Set I/C`, a signed current is read when it is given directly, and a positive factor and the direction cell when it is capacity-based. OCV: the rest time `tR` |
| Tafel Plot, CV, LSV | Whether the scan rate is a positive number and the unit cell is filled in |
| External Application | That the application name is filled in |

Numbers mean different things for techniques and for sequences. For example, "return to Ns 0 inside the MB of technique 2" and "return from the Loop of technique 3 to technique 1" are checked separately. MB limits and record conditions are checked only for the slots that are active in each column.

When the `Ns` row of an MB, MG or MP is omitted and every parameter has a single column, that column is treated as `Ns 0` and checked the same way; `--summary` also shows one sequence. When there are several columns but no `Ns` row, MB reports `MB-NS`, and MG and MP report `MOD-NS`.

## Coverage warnings

Parts without specific rules may still be valid files. In the following cases the linter therefore issues a warning instead of an error, to show what was not checked.

| Code | Target | Meaning |
| --- | --- | --- |
| `COVERAGE-TECHNIQUE` | A technique name that is not in the "Checks" table | Only the common structure is checked; values are not interpreted. Names are matched exactly, so derived techniques such as GCPL2 also end up here |
| `COVERAGE-MB-MODE` | An MB `ctrl_type` of CP, CR or GEIS (types 11.72.4 kept), or, in a file without a version, anything other than CC, CV, CC-CV, PEIS, Loop and Rest | The control values of that column are not checked. Limits and record conditions are |
| `COVERAGE-MB-LIMIT` | An active MB limit type other than `Time, Ewe, Ece, Ewe-Ece, I, \|I\|, \|Q\|, Power` | Not a type that 11.72.4 was seen to keep. 11.72.4 replaced unknown types with Time |
| `COVERAGE-MB-RECORD` | An active MB record type that is a limit type other than `Time, Ewe` (such as `I`) | Not a record type that was seen to be kept. Unknown names give `MB-RECORD-TYPE` |
| `COVERAGE-LAYOUT` | Row order of GCPL and MB | The row order is not checked for BT-Lab files, EC-Lab files without a version, or EC-Lab releases other than the 11.50, 11.62 and 11.72 series |

## Values EC-Lab 11.50, 11.62 and 11.72 correct

In EC-Lab 11.50, 11.62 and 11.72 files (or files to which `--assume-ec-lab` applies one of these releases), a Loop target `+12` is checked as technique 12, including that it refers to a preceding technique. The warnings below are based on observations on a virtual VMP-300 in 11.62.9. 11.72.4 gets the same warnings, because for all 81 labeled mutants both whether it accepted them and the values it saved matched 11.62.9. For 11.50, the same 81 mutants were carried over to the 11.50 seed file (which has no MB `lim1_Qprev_pct` row), and all 81 matched.

| Code | Target |
| --- | --- |
| `GCPL-NS0` | At GCPL Ns 0, one of `Is, t1, dE1, dt1, EM, tM, Im, dI/dt, dq, dtq, dQM, dxM` is nonzero. Ns 0 is a rest-only step (`tR`), and EC-Lab set these to 0. Put the first current step at Ns 1 |
| `GCPL-LOOP-TARGET` | A GCPL `nc cycles` is positive while `goto Ns'` is 0. EC-Lab 11.72.4 reset `goto Ns'` and `nc cycles` to 0 with "Ns' must be > 0" |
| `MB-TIME-UNIT` | The unit of an active Time limit is outside the choices `d, h, mn, s, ms` |
| `MB-PEIS-FREQ-UNIT` | The unit of the start or end frequency of a PEIS inside an MB is outside the choices `MHz, kHz, Hz, mHz, uHz` |
| `PEIS-AMPLITUDE` | In Single sine mode of a normal PEIS, `Va (mV)` holds a string that cannot be read as a number |
| `NATIVE-ROWS` | The order of the row labels of OCV, CA, CP, CV, LSV, PEIS (Single sine), GEIS (Single sine), BCD, GCPL or Loop differs from the files the three releases saved. EC-Lab 11.72.4 reads rows by label: it did not read a CV `Reverse scan` (correctly `Reverse Scan`) and saved the default 0 |
| `MB-ACTION` | The action of an active MB limit is not one of `Next sequence, Goto sequence, Stop`. 11.72.4 replaced `End technique` and unknown names with `Next sequence` (`Stop experiment` and `Stop technique` were kept as `Stop`) |
| `MB-LIMIT-TYPE` | An active MB limit type is `Q`. 11.72.4 saved it as `\|Q\|` |
| `MB-MODE` | An MB `ctrl_type` other than the types 11.72.4 kept (CC, CV, CC-CV, Rest, CP, CR, PEIS, GEIS, Loop). CA, OCV and unknown names became CC |
| `MB-SIGN` | In an MB CC or CC-CV, an absolute-current `ctrl1_val` is negative. 11.72.4 takes the direction from `charge/discharge`, and saved a negative value with Discharge as a positive value |
| `MB-CC-REFERENCE` | The `ctrl1_val_vs` of an MB CC is blank or `Ictrl`. EC-Lab filled a blank with `<None>` or with `Ictrl` (relative to the previous control current) depending on the column, and noted for `Ictrl` that "it will not be possible to apply I vs. Ictrl". Write `<None>` for an absolute current |
| `VS-REFERENCE` | A technique's `vs.` row, or the `ctrl1_val_vs` of an MB CC or CV, is blank, or is not one of `Ref, Eoc, Ectrl, Emeas` for a potential or `<None>, Ictrl` for a current. EC-Lab turned `Li` into `Eoc` and a CC `Ref` into `<None>`. A blank CV `vs.` and a blank MB CV reference became `Eoc` |
| `MB-LIMIT-UNIT` | The unit of an active MB limit or record condition does not fit the quantity of its type (`V, mV` for Ewe, Ece and Ewe-Ece; a current for I and \|I\|; a charge such as `mA.h` for \|Q\|). EC-Lab kept the number and replaced only the unit (`V` on \|I\| became `mA`, and `mAh` became `mA.h`) |
| `MB-RECORD-TYPE` | An active MB record type is an unknown name. EC-Lab made it `Time` |
| `MB-COMP` | The comparison of an active MB limit (other than Time) is neither `<` nor `>`. EC-Lab 11.50 turned `>=` and `=>` into `<` (reversing the stop condition) |
| `MB-DIRECTION` | The `charge/discharge` of an MB CC or CC-CV is neither `Charge` nor `Discharge`. EC-Lab 11.50 turned `charge` (lower case) and `Plating` into `Discharge` |
| `DECIMALS` | MB `ctrl1_val` to `ctrl3_val`, the values of active MB limits and record conditions, or GCPL `Is` have four or more fraction digits (trailing zeros not counted). EC-Lab 11.50 saved them rounded to three decimals (`0.0785` → `0.079`, `3.6125` → `3.612`). Written in a smaller unit, as `78.5`, the value is kept |

A Time limit compared with anything other than `>` is reported as the error `MB-TIME-COMP`: EC-Lab refused to accept it with "Only '>' is allowed with time limits". In an MB CC or CC-CV whose `Apply I/C` is `I`, a `ctrl1_val_unit` that is not a current unit is reported as the error `MB-UNIT` (EC-Lab 11.50 kept the number of an `xA` value but made its unit `mA`, raised `I Range` from 100 uA to 100 mA, and accepted the file. Because the value becomes 1000 times larger, this is treated as a mistake rather than a correction).

`GCPL-NS0` was confirmed in all three releases with mutant labels and zero-context test files (a rest-only step at Ns 1 or later keeps its `dt1`). A blank CV `vs.` also became `Eoc` in all three releases. `GCPL-LOOP-TARGET`, the rows from `NATIVE-ROWS` to `MB-RECORD-TYPE`, and `MB-TIME-COMP` were confirmed by loading the same 71 test files into virtual VMP-300 channels in 11.72.4 and 11.50: whether each file was accepted and the saved values all matched (`MB-TIME-UNIT`, `MB-PEIS-FREQ-UNIT` and `PEIS-AMPLITUDE` were confirmed in all three releases with mutant labels). 11.62 is assumed to behave the same way. `DECIMALS`, `MB-COMP` and `MB-DIRECTION` are replacements observed on a virtual VMP3 in 11.50 and are assumed to hold in 11.62 and 11.72 as well (PEIS `E (V)` and similar values kept four decimals, so they are not covered). Anything 11.72.4 loaded without a note (such as a current above a fixed `I Range`) is not checked.

By default warnings are shown and processing continues. `--strict` treats both coverage warnings and correction warnings as exit code `1`. [Native verification examples and how to reproduce them](dataset/README.md)

## Device limits

When the header's `Device :` is `VMP3` or `VMP-300`, the linter warns about settings the instrument does not have. All of them are settings that the virtual instruments of EC-Lab 11.50, 11.62.9 and 11.72.4 replaced with other values on loading. Only the VMP-300 EIS frequency ceiling differed between releases, so it applies only to files whose version line (or `--assume-ec-lab`) is 11.50 or 11.62. The other items do not depend on the release and also apply to BT-Lab files.

| Code | Target | VMP3 | VMP-300 |
| --- | --- | --- | --- |
| `EIS-FREQ-MAX` | `fi` and `ff` of PEIS and GEIS; start and end frequencies of a PEIS inside an MB | Values above 1 MHz. EC-Lab asked for confirmation and set 1 MHz | Values above 7 MHz in 11.50 and 11.62 files. EC-Lab 11.50 and 11.62.9 set 7 MHz. 11.72.4 kept even 10 MHz, so 11.72 files get no warning |
| `DEVICE-BANDWIDTH` | `Bandwidth` of every technique (each column) | Values above 7. EC-Lab set 7 | Values above 9. EC-Lab set 9 |
| `DEVICE-I-RANGE` | `I Range` of every technique (each column) | `100 nA` and `10 nA`; EC-Lab set `10 mA`. Names other than the choices (`Auto, 1 A, 100 mA, 10 mA, 1 mA, 100 uA, 10 uA, 1 uA`) are warned about too | Names other than the choices (the names above plus `100 nA, 10 nA`). 11.72.4 replaced `100 µA` with `10 mA`; the correct name is `100 uA` |

Frequencies are converted between units and compared exactly, so `1001.000 kHz` is also warned about on a VMP3. All three releases corrected only values given in MHz to 1 MHz and saved this value unchanged. The VMP-300's `100 nA` and `10 nA` were refused in files whose analog filter (`Ewe,I filtering`) is `<None>`; this condition is not checked. [Observations by device](dataset/README.md)

## Supported formats and scope

The first line may be `EC-LAB SETTING FILE` or `BT-LAB SETTING FILE`. CRLF and LF line endings and files with or without a UTF-8 BOM are supported. The labels and cells of `Ns` tables are split as 20-byte fields, and blank cells in between are kept. A field that cannot be read as UTF-8 is mapped to characters byte by byte, so a non-UTF-8 unit symbol does not shift the following columns. The character encoding of arbitrary Japanese strings in older formats is not detected. In techniques other than MB, MG and MP that have no `Ns`, everything after the label is treated as one value, so long strings are kept.

Unknown techniques, rows and control modes are read as well, and the common structural checks apply to them. An unknown row added to a supported technique gives no warning by itself. What is checked in depth is listed in the "Checks" table, and number and unit cells are checked for the conditions and formats in that table. Device-specific ranges are judged only for the items under "Device limits", and the soundness of the experimental conditions is not judged.

`MpsLint.parse` extracts techniques, parameter rows and cells with line numbers from bytes, and `MpsLint.lint` returns an array of diagnostics that distinguishes errors from warnings. When you build these from Lean with named fields, `Diagnostic.severity` defaults to `.error` and `Document.software` to `.ecLab`. Code that uses the older three-argument positional constructors (`⟨…⟩` or `.mk`) must add this fourth argument at the end of each. The regression tests run on settings assembled in code and on the bundled synthetic MPS files. In the Rust version, `parse` (bytes and a release equivalent to `--assume-ec-lab`) and `lint` of the crate `mps_lint` play the same roles.

The EC-Lab release that saved a file is read from the header line `EC-LAB for windows v… (software)`. When the EC-Lab release cannot be determined, `COVERAGE-LAYOUT` is reported for the row order of GCPL and MB. For example, `mps-lint --assume-ec-lab=11.50 file.mps` checks the row order of that release. `11.50`, `11.62` and `11.72` can be given. A version in the file takes precedence.

## Source layout

| Module | Responsibility |
| --- | --- |
| `MpsLint/Model.lean`, `Parser.lean` | Types for rows, cells, techniques and diagnostics, and reading them from a settings file |
| `MpsLint/Rules/Fields.lean`, `Sequences.lean` | Checks of required values, numbers and durations, and of the shape, column numbers and targets of sequence tables |
| `MpsLint/Rules/Linked.lean` | Loop and Wait references across techniques |
| `MpsLint/Rules/EcLabLayout.lean` | Row order of MB and GCPL in the EC-Lab 11.50, 11.62 and 11.72 series |
| `MpsLint/Rules/Device.lean` | EIS frequency, Bandwidth and I Range limits by the header's `Device` |
| `MpsLint/Rules/ModularControl.lean`, `ModuloBat.lean`, `Cccv.lean` | Mode-specific control of MG and MP, MB control and conditions, and CCCV conditions by stage |
| `MpsLint/Rules/Standard.lean` | Technique-specific parameters and repeats of OCV, CV, EIS and others |
| `MpsLint/Lint.lean`, `Main.lean` | Applying the rules for each technique and collecting the diagnostics; CLI input and output |
| `rust/src/` | The Rust version. `text.rs` reproduces Lean's handling of strings and numbers (`_` separators in `String.toNat?`, ASCII-only case conversion, strict UTF-8 checks, and so on); every other module corresponds one to one with the Lean file of the same name |
| `rust/tests/`, `scripts/parity.py` | The ported regression tests and CLI tests, and the output parity check against the Lean version |

`MpsLintTests/` holds regression tests by syntax and by technique, and shared helpers that build fictitious inputs.

## Versioning

Releases follow [Semantic Versioning 2.0.0](https://semver.org/). Tags have the form `vX.Y.Z` (for example `v0.1.0`; a pre-release adds a part after `-`, as in `v0.2.0-rc.1`), and the tag without its `v` must equal `version` in `rust/Cargo.toml`. Pushing the tag runs the [release workflow](.github/workflows/release.yml), which publishes the Rust binaries for macOS (arm64), Windows (x64) and Linux (x64, musl) and `SHA256SUMS.txt` as a GitHub release. A tag that is not in SemVer form or does not match `rust/Cargo.toml` is not released.

## License

MIT License. See [LICENSE](LICENSE) for the full text.
