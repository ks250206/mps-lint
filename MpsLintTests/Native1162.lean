import MpsLintTests.Support

namespace MpsLintTests

open MpsLint

private def fixture (stem : String) : IO String :=
  IO.FS.readFile (System.FilePath.mk "dataset" / "vmp300" / (stem ++ ".mps"))

private def warnings (src : String) := codesOf .warning (parse src.toUTF8)

def checkNative1162 : IO Unit := do
  let linked ← fixture "linked"
  let target := fun dest => changed linked "goto Ne" ["12"] [dest]
  checkCodes "signed positive Loop target" (target "+12") []
  checkCodes "signed out-of-range target" (target "+13") ["MPS-TECH-TARGET"]
  for dest in ["+", "++12", "-12", "+1.2"] do
    checkCodes "malformed Loop target" (target dest) ["MPS-INTEGER"]
  let noVersion := (target "+12").replace "EC-LAB for windows v11.62 (software)" ""
  check (codesOf .error (parse noVersion.toUTF8 (some (11, 62))) == []) "assumed 11.62 Loop target"
  check (codesOf .error (parse noVersion.toUTF8) == ["MPS-INTEGER"]) "unversioned Loop target"

  let gcpl ← fixture "gcpl"
  let rest := changed gcpl "dt1 (s)" ["0.000","1.000"] ["1.000","1.000"]
  check (warnings rest == ["GCPL-REST-INTERVAL"]) "rest-only recording interval"
  check (warnings (changed rest "t1 (h:m:s)" ["0:00:00.000","0:10:00.000"]
    ["0:00:01.000","0:10:00.000"]) == []) "active first phase"
  check (warnings (rest.replace "v11.62" "v11.50") == ["GCPL-REST-INTERVAL"]) "11.50 rest-only recording interval"
  check (warnings (rest.replace "EC-LAB SETTING FILE" "BT-LAB SETTING FILE") == ["COVERAGE-LAYOUT"])
    "GCPL native correction does not apply to BT-Lab"

  let mb ← fixture "mb"
  check (warnings (changed mb "lim1_value_unit" ["h","h"] ["mA","h"]) == ["MB-TIME-UNIT"])
    "active time limit"
  check (warnings (changed mb "lim1_value_unit" ["h","h"] ["h","mA"]) == [])
    "unused limit retains no active time setting"
  for unit in ["d", "h", "mn", "s", "ms"] do
    check (warnings (changed mb "lim1_value_unit" ["h","h"] [unit,"h"]) == []) "native time unit"
  check (warnings (changed mb "ctrl2_val_unit" ["V","kHz"] ["V","mA"]) == ["MB-PEIS-FREQ-UNIT"])
    "PEIS start frequency"
  check (warnings (changed mb "ctrl3_val_unit" ["mA","Hz"] ["mA","mA"]) == ["MB-PEIS-FREQ-UNIT"])
    "PEIS end frequency"
  -- 1 of each unit, so that 1 MHz stays within the VMP-300's 7 MHz ceiling in 11.62.
  let one := changed mb "ctrl2_val" ["3.600","100.000"] ["3.600","1.000"]
  for unit in ["MHz", "kHz", "Hz", "mHz", "uHz"] do
    check (warnings (changed one "ctrl2_val_unit" ["V","kHz"] ["V",unit]) == []) "native frequency unit"

  let peis ← fixture "peis"
  let bad := changed peis "Va (mV)" ["10.000"] ["abc"]
  check (warnings bad == ["PEIS-AMPLITUDE"]) "nonnumeric single-sine amplitude"
  check (warnings (bad.replace "v11.62" "v11.50") == ["PEIS-AMPLITUDE"]) "11.50 nonnumeric single-sine amplitude"

  -- EC-Lab 11.72.4 saved the same rows as 11.62.9 and kept or corrected the same mutants.
  let as1172 (src : String) := src.replace "v11.62 (software)" "v11.72 (software)"
  check (codesOf .error (parse (as1172 (target "+12")).toUTF8) == []) "11.72 Loop target"
  check (warnings (as1172 rest) == ["GCPL-REST-INTERVAL"]) "11.72 rest-only recording interval"
  check (warnings (as1172 (changed mb "lim1_value_unit" ["h","h"] ["mA","h"])) == ["MB-TIME-UNIT"])
    "11.72 active time limit"
  check (warnings (as1172 (changed mb "ctrl2_val_unit" ["V","kHz"] ["V","mA"])) == ["MB-PEIS-FREQ-UNIT"])
    "11.72 PEIS start frequency"
  check (warnings (as1172 bad) == ["PEIS-AMPLITUDE"]) "11.72 nonnumeric single-sine amplitude"
  let assumed := (bad.replace "EC-LAB for windows v11.62 (software)" "").toUTF8
  check (codesOf .warning (parse assumed (some (11, 72))) == ["PEIS-AMPLITUDE"]) "assumed 11.72"

  -- EC-Lab 11.50 kept or corrected the same mutants of its own seed, which has no lim*_Qprev_pct rows.
  let old ← IO.FS.readFile (System.FilePath.mk "dataset" / "ec-lab-11.50" / "vmp300-linked.mps")
  checkCodes "11.50 seed" old []
  check (codesOf .error (parse (changed old "goto Ne" ["12"] ["+12"]).toUTF8) == []) "11.50 Loop target"
  for (key, before, after, code) in [
      ("dt1 (s)", ["0.000", "1.000"], ["1.000", "1.000"], "GCPL-REST-INTERVAL"),
      ("Va (mV)", ["10.000"], ["abc"], "PEIS-AMPLITUDE"),
      ("lim1_value_unit", ["h", "h"], ["mA", "h"], "MB-TIME-UNIT"),
      ("ctrl2_val_unit", ["V", "kHz"], ["V", "mA"], "MB-PEIS-FREQ-UNIT")] do
    check (warnings (changed old key before after) == [code]) s!"11.50 {key}"

end MpsLintTests
