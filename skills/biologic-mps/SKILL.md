---
name: biologic-mps
description: Create Bio-Logic EC-Lab or BT-Lab .mps experiment settings, including linked techniques, Modulo Bat sequences, CC-CV, PEIS and Loop. Serialize the protocol and verify the saved file with mps-lint.
---

# Bio-Logic MPS authoring

Translate the requested experiment into an ordered list of techniques. Within each sequence table use one column per step. Record the control basis, units, sign convention, reference potential, stop/advance action and repetition counts. Label example values when the user asks for a demonstration. For a measurement recipe, resolve missing conditions that would change the intended experiment, such as current versus current density or the direction of electrodeposition.

Use the target software version's technique manual and an authorized export to identify field names and order. Preserve repeated labels such as `vs.` and `Set I/C`. Generate fresh metadata for a new file. A private export may contain instrument identifiers, local paths and specimen details.

## Writing a file

Create a UTF-8 JSON specification with `format` set to `EC-Lab` or `BT-Lab`, optional `metadata` header lines, and an ordered `techniques` array. Each technique has a `name` and ordered `rows`. A row is an array of strings containing its label followed by one value per column. An empty string retains a blank cell. For example, a two-sequence MB has rows such as `["Ns","0","1"]` and `["ctrl_type","CC-CV","PEIS"]`. Complete the other required and active rows using the protocol's schema. The [synthetic linked example](examples/linked-cccv-peis.json) is a runnable specification for OCV, PEIS, BCD, GCPL, MB (CC-CV then PEIS), and a Loop returning to MB once. Its absolute currents and voltage window are demonstration values.

Use the bundled writer relative to the installed skill directory. It pads table fields to 20 **bytes**, writes CRLF, invokes the actual CLI, and creates the named output only after lint succeeds. Choose an existing output directory and a fresh filename.

```sh
python3 "$skill_dir/scripts/write_mps.py" protocol.json experiment.mps --linter "$lint_bin"
```

Set `skill_dir` to the folder containing this SKILL.md. Use an installed `mps-lint` or build the CLI with `lake build` in the [linter checkout](https://github.com/ks250206/mps-lint) and set `lint_bin` to the absolute path of `.lake/build/bin/mps-lint`. The skills installer distributes the writer and instructions. Building the CLI requires Lean/Lake with the checkout's pinned toolchain.

The linked example targets VMP3 with EC-Lab 11.50. To generate its VMP-300 / EC-Lab 11.62 variant (including 11.62.9), apply the bundled jq filter to that example before invoking the writer.

```sh
jq -f "$skill_dir/examples/linked-vmp300-11.62.jq" \
  "$skill_dir/examples/linked-cccv-peis.json" > linked-11.62.json
python3 "$skill_dir/scripts/write_mps.py" linked-11.62.json linked-11.62.mps --linter "$lint_bin"
```

Set the EC-Lab software header and device to match the intended native layout. For a file missing the software header, use `mps-lint --assume-ec-lab=11.50 file.mps`, `--assume-ec-lab=11.62` or `--assume-ec-lab=11.72` to check the expected GCPL and MB row positions. A declared version takes precedence. EC-Lab 11.72.4 saved the same rows as 11.62.9.

Set `Device :` to the target instrument. The linter warns about settings that EC-Lab 11.50, 11.62.9 and 11.72.4 replaced on that model: for `VMP3`, EIS frequencies above 1 MHz (`fi`, `ff`, MB PEIS start and end), `Bandwidth` above 7 and the `100 nA` and `10 nA` current ranges; for `VMP-300`, `Bandwidth` above 9, and EIS frequencies above 7 MHz in files saved by 11.50 or 11.62 (11.72.4 kept 10 MHz).

## Indexing and controls

- Number outer techniques from 1 and MB sequences from 0. An outer Loop uses `goto Ne` for the target technique and `nt times` for additional passes. An MB Loop uses `ctrl_seq` in the local sequence table. Work through the execution order for at least one repeat.
- The native MB control token is `CC-CV`. With `Apply I/C = I`, set `ctrl1_val` and its current unit. With `C / N` or `C x N`, set a positive `N` and identify the capacity used. Set `ctrl2_val` and its voltage unit for the CC-to-CV transition and `ctrl3_val` and its current unit for the CV cutoff. Specify charge/discharge direction and independent time limits when applicable.
- In MB PEIS those same three fields carry AC amplitude, start frequency and end frequency. The standalone PEIS technique uses `Va (mV)`, `fi` and `ff` with their frequency units. Check both sweep direction and DC bias for the target format.
- `lim_nb` and `rec_nb` activate a number of slots **per sequence**. Fill each active slot, including its comparator/action or recording unit as applicable.
- BCD uses a separate `Set I/C` row for each leg. With absolute currents, give `Is1` and `Is2` opposite signs even when the same-rate box is checked. With a capacity rate, use the leg's sign selector and positive factor.
- In plain GCPL, serialize a numeric `EM (V)` even at Ns 0. The disabled final-potential test `EL (V)` accepts `pass`. Both target releases save `delta SoC (%)` between `dxM` and `tR (h:m:s)`; use `pass` for a disabled SoC limit.
- In an MB limit slot, 11.50 saves `lim1_comp` followed by `lim1_Q`. In 11.62 and 11.72, `lim1_Qprev_pct` sits between them. Apply the same order to additional saved slots. An active Time limit requires a positive duration. In EC-Lab, check that the linked example displays 1 h and a 1 s record at Ns 0 after import.

Lines tagged `warning:` with a `COVERAGE-` code name a technique, MB control mode or row layout that the linter reads but does not interpret. The writer still saves the file. Check those parts against an authorized export. For EC-Lab 11.50, 11.62 and 11.72 also inspect warnings about GCPL rest intervals, MB time and PEIS frequency units, and nonnumeric PEIS amplitude. `EIS-FREQ-MAX` and `DEVICE-` warnings name a value the declared device lacks. Use `--strict` to fail on either kind of warning. Unknown parameter rows in recognized techniques can still pass silently.

Read the saved bytes back and compare technique order, per-step controls and actual loop destinations against the requested schedule. Inspect every relevant unit and condition even after a clean lint. Report exit status, coverage warnings, assumptions, and whether EC-Lab or BT-Lab import was actually tested.

For native validation on EC-Lab 11.50, 11.62.9 or 11.72.4, follow the [OLECOM MODE operating guide (Japanese)](references/ec-lab-ole-com.md). EC-Lab 11.50 does not load a file whose `Device :` differs from the channel's instrument (`LoadSettings` returns 0), and it rejects MB limit slots that contain the 11.62 `lim1_Qprev_pct` rows. Record the COM load result, whether EC-Lab accepted the settings (Read mode, or Modify mode with a new line in Messages; 11.72 shows Messages only after **View → Messages**), and the re-exported values separately.
