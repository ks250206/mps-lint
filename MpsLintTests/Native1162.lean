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

  -- GCPL Ns 0 runs only its rest: EC-Lab 11.72.4 set every current-step row there to 0, including an
  -- active first phase, and kept dt1 in a rest-only step at Ns 1.
  let gcpl ← fixture "gcpl"
  let rest := changed gcpl "dt1 (s)" ["0.000","1.000"] ["1.000","1.000"]
  check (warnings rest == ["GCPL-NS0"]) "rest-only recording interval"
  check (warnings (changed rest "t1 (h:m:s)" ["0:00:00.000","0:10:00.000"]
    ["0:00:01.000","0:10:00.000"]) == ["GCPL-NS0"]) "active first phase"
  check (warnings (changed gcpl "Is" ["0.000","0.100"] ["0.150","0.100"]) == ["GCPL-NS0"]) "Ns 0 current"
  for (key, before, after) in [("dxM", ["0.000","0.000"], ["0.100","0.000"]),
      ("dI/dt", ["0.000","0.000"], ["0.010","0.000"]), ("dq", ["0.000","0.000"], ["0.010","0.000"])] do
    check (warnings (changed gcpl key before after) == ["GCPL-NS0"]) s!"Ns 0 {key}"
  let restAt1 := changed (changed (changed gcpl "Is" ["0.000","0.100"] ["0.000","0.000"])
    "t1 (h:m:s)" ["0:00:00.000","0:10:00.000"] ["0:00:00.000","0:00:00.000"]) "EM (V)" ["0.000","3.550"] ["0.000","0.000"]
  check (warnings restAt1 == []) "rest-only step at Ns 1 keeps dt1"
  check (warnings (rest.replace "v11.62" "v11.50") == ["GCPL-NS0"]) "11.50 rest-only recording interval"
  -- A GCPL loop must return to Ns 1 or later; EC-Lab reset goto Ns' 0 with nc cycles 9 to 0 and 0.
  let loop (dest : String) := changed (changed gcpl "goto Ns'" ["0","0"] ["0",dest]) "nc cycles" ["0","0"] ["0","2"]
  check (warnings (loop "0") == ["GCPL-LOOP-TARGET"]) "GCPL loop to Ns 0"
  check (warnings (loop "1") == []) "GCPL loop to Ns 1"
  check (warnings (changed gcpl "nc cycles" ["0","0"] ["2","0"]) == ["GCPL-LOOP-TARGET"]) "GCPL loop at Ns 0"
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
  check (warnings (as1172 rest) == ["GCPL-NS0"]) "11.72 rest-only recording interval"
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
      ("dt1 (s)", ["0.000", "1.000"], ["1.000", "1.000"], "GCPL-NS0"),
      ("Va (mV)", ["10.000"], ["abc"], "PEIS-AMPLITUDE"),
      ("lim1_value_unit", ["h", "h"], ["mA", "h"], "MB-TIME-UNIT"),
      ("ctrl2_val_unit", ["V", "kHz"], ["V", "mA"], "MB-PEIS-FREQ-UNIT")] do
    check (warnings (changed old key before after) == [code]) s!"11.50 {key}"

  -- Zero-context protocol checks, from files EC-Lab 11.72.4 imported on a VMP-300 channel.
  -- It read CV rows by label: `Reverse scan` loaded with "cannot read all parameters" and saved 0.
  let cv ← fixture "cv"
  check (warnings (cv.replace "Reverse Scan" "Reverse scan") == ["NATIVE-ROWS"]) "misspelled CV row"
  check (warnings (cv.replace (row "Step percent" ["50"] ++ "\r\n") "") == ["NATIVE-ROWS"]) "missing CV row"
  check (warnings (cv.replace "v11.62" "v11.50" |>.replace "Reverse Scan" "Reverse scan") == ["NATIVE-ROWS"])
    "11.50 misspelled CV row"
  check (warnings ((cv.replace "Reverse Scan" "Reverse scan").replace "EC-LAB for windows v11.62 (software)" "") == [])
    "row labels are checked only for a native release"
  for stem in ["bcd", "ca", "cp", "cv", "gcpl", "geis", "linked", "lsv", "mb", "ocv", "peis"] do
    check (warnings (← fixture stem) == []) s!"native rows of {stem}"
  -- I Range names: EC-Lab saved `100 µA` as 10 mA and kept `100 uA`.
  check (warnings (changed mb "I Range" ["1 mA","1 mA"] ["100 µA","1 mA"]) == ["DEVICE-I-RANGE"]) "micro sign range"
  check (warnings (changed mb "I Range" ["1 mA","1 mA"] ["100 uA","1 mA"]) == []) "ASCII micro range"
  check (warnings (changed mb "I Range" ["1 mA","1 mA"] ["7 mA","1 mA"]) == ["DEVICE-I-RANGE"]) "invented range"
  -- MB tokens EC-Lab replaced: actions with Next sequence, Q with |Q|, unknown modes with CC.
  for action in ["End technique", "End experiment", "Next technique"] do
    check (warnings (changed mb "lim1_action" ["Next sequence","Next sequence"] [action,"Next sequence"]) ==
      ["MB-ACTION"]) s!"MB action {action}"
  for action in ["Stop", "Stop experiment", "Goto sequence"] do
    check (warnings (changed mb "lim1_action" ["Next sequence","Next sequence"] [action,"Next sequence"]) == [])
      s!"MB action {action}"
  check (warnings (changed mb "lim1_action" ["Next sequence","Next sequence"] ["Next sequence","End technique"]) == [])
    "inactive limit slot"
  check (warnings (changed mb "lim1_type" ["Time","Time"] ["Q","Time"]) == ["MB-LIMIT-TYPE"]) "Q limit"
  check (warnings (changed mb "lim1_type" ["Time","Time"] ["FOO","Time"]) == ["COVERAGE-MB-LIMIT"]) "unknown limit"
  for mode in ["CA", "OCV", "CC-CV-CV"] do
    check (warnings (changed mb "ctrl_type" ["CC-CV","PEIS"] [mode,"PEIS"]) == ["MB-MODE"]) s!"MB mode {mode}"
  check (warnings (changed mb "ctrl_type" ["CC-CV","PEIS"] ["CP","PEIS"]) == ["COVERAGE-MB-MODE"]) "MB mode CP"
  -- EC-Lab re-saved -0.100 mA with Discharge as 0.100 mA: the direction belongs to charge/discharge.
  check (warnings (changed mb "ctrl1_val" ["0.200","10.000"] ["-0.200","10.000"]) == ["MB-SIGN"]) "negative MB current"

  -- References. EC-Lab 11.72.4 filled a blank CC ctrl1_val_vs with <None> or Ictrl and noted it could not
  -- apply I vs. Ictrl; it kept <None>, saved Ref on a CC as <None>, and saved Li and a blank CV reference as Eoc.
  let cc := changed mb "ctrl_type" ["CC-CV","PEIS"] ["CC","PEIS"]
  let ccVs := fun vs => warnings (changed cc "ctrl1_val_vs" ["",""] [vs,""])
  check (warnings cc == ["MB-CC-REFERENCE"]) "blank CC reference"
  check (ccVs "<None>" == []) "absolute CC current"
  check (ccVs "Ictrl" == ["MB-CC-REFERENCE"]) "CC current against Ictrl"
  check (ccVs "Ref" == ["VS-REFERENCE"]) "potential reference on a CC"
  let cvm := changed (changed mb "ctrl_type" ["CC-CV","PEIS"] ["CV","PEIS"])
    "current/potential" ["current","current"] ["potential","current"]
  let cvVs := fun vs => warnings (changed cvm "ctrl1_val_vs" ["",""] [vs,""])
  check (warnings cvm == ["VS-REFERENCE"]) "blank CV reference"
  for vs in ["Ref", "Eoc", "Ectrl", "Emeas"] do
    check (cvVs vs == []) s!"CV against {vs}"
  check (cvVs "Li" == ["VS-REFERENCE"]) "unknown CV reference"
  let peis ← fixture "peis"
  check (warnings (changed peis "vs." ["Eoc"] ["Li"]) == ["VS-REFERENCE"]) "unknown PEIS reference"
  check (warnings (changed peis "vs." ["Eoc"] ["Ref"]) == []) "PEIS against Ref"
  check (warnings (changed cv "vs." ["Eoc"] [""]) == List.replicate 4 "VS-REFERENCE") "blank CV references"
  check (warnings ((changed peis "vs." ["Eoc"] ["Li"]).replace "EC-LAB for windows v11.62 (software)" "") == [])
    "references are checked only for a native release"
  -- Limit and record units: EC-Lab kept the number and saved V on |I| as mA and mAh on |Q| as mA.h.
  let limit := fun ty unit => warnings (changed (changed mb "lim1_type" ["Time","Time"] [ty,"Time"])
    "lim1_value_unit" ["h","h"] [unit,"h"])
  check (limit "|I|" "V" == ["MB-LIMIT-UNIT"]) "|I| limit in V"
  check (limit "|I|" "mA" == []) "|I| limit in mA"
  check (limit "|Q|" "mAh" == ["MB-LIMIT-UNIT"]) "|Q| limit in mAh"
  check (limit "|Q|" "mA.h" == []) "|Q| limit in mA.h"
  check (limit "Ewe" "mV" == []) "Ewe limit in mV"
  let record := fun ty unit => warnings (changed (changed mb "rec1_type" ["Time","Time"] [ty,"Time"])
    "rec1_value_unit" ["s","s"] [unit,"s"])
  check (record "FOO" "s" == ["MB-RECORD-TYPE"]) "unknown record type"
  check (record "Ewe" "mV" == []) "Ewe record in mV"
  check (record "Ewe" "mA" == ["MB-LIMIT-UNIT"]) "Ewe record in mA"
  check (record "I" "mA" == ["COVERAGE-MB-RECORD"]) "untested record type"
  -- EC-Lab rejected a Time limit compared with <=: "Only '>' is allowed with time limits".
  for comp in ["<=", "<"] do
    check (codesOf .error (parse (changed mb "lim1_comp" [">",">"] [comp,">"]).toUTF8) == ["MB-TIME-COMP"])
      s!"Time limit with {comp}"
  check (codesOf .error (parse (changed mb "lim1_comp" [">",">"] [">","<"]).toUTF8) == []) "inactive Time limit"
  -- EC-Lab 11.50 saved `=>` and `>=` on an Ewe limit as `<`, a charge/discharge of `charge` or `Plating`
  -- as Discharge, and an unknown CC current unit as mA.
  let ewe := changed (changed mb "lim1_type" ["Time","Time"] ["Ewe","Time"]) "lim1_value_unit" ["h","h"] ["V","h"]
  for comp in ["=>", ">="] do
    check (warnings (changed ewe "lim1_comp" [">",">"] [comp,">"]) == ["MB-COMP"]) s!"Ewe limit with {comp}"
  check (warnings (changed ewe "lim1_comp" [">",">"] ["<",">"]) == []) "Ewe limit with <"
  for dir in ["charge", "Plating"] do
    check (warnings (changed mb "charge/discharge" ["Charge","Charge"] [dir,"Charge"]) == ["MB-DIRECTION"])
      s!"charge/discharge {dir}"
  check (warnings (changed mb "charge/discharge" ["Charge","Charge"] ["Discharge","Charge"]) == []) "Discharge"
  let absolute := changed cc "ctrl1_val_vs" ["",""] ["<None>",""]
  check (codesOf .error (parse (changed absolute "ctrl1_val_unit" ["mA","mV"] ["xA","mV"]).toUTF8) == ["MB-UNIT"])
    "unknown CC current unit"
  check (codesOf .error (parse (changed absolute "ctrl1_val_unit" ["mA","mV"] ["uA","mV"]).toUTF8) == []) "CC in uA"
  -- Decimals: EC-Lab 11.50 saved MB control, limit and record values and GCPL Is with three decimals
  -- (0.0785 -> 0.079, 3.6125 -> 3.612) and kept 78.5.
  check (warnings (changed mb "ctrl1_val" ["0.200","10.000"] ["0.0785","10.000"]) == ["DECIMALS"]) "MB current decimals"
  check (warnings (changed mb "ctrl1_val" ["0.200","10.000"] ["0.1570","10.000"]) == []) "trailing zeros"
  check (warnings (changed mb "ctrl2_val" ["3.600","100.000"] ["3.6125","100.000"]) == ["DECIMALS"]) "MB voltage decimals"
  check (warnings (changed mb "lim1_value" ["1.000","1.000"] ["3.6125","1.000"]) == ["DECIMALS"]) "limit decimals"
  check (warnings (changed mb "rec1_value" ["1.000","1.000"] ["0.0785","1.000"]) == ["DECIMALS"]) "record decimals"
  check (warnings (changed gcpl "Is" ["0.000","0.100"] ["0.000","0.0785"]) == ["DECIMALS"]) "GCPL current decimals"
  check (warnings (changed gcpl "Is" ["0.000","0.100"] ["0.000","78.5"]) == []) "GCPL current in a smaller unit"
  check (warnings ((changed mb "ctrl1_val" ["0.200","10.000"] ["0.0785","10.000"]).replace
    "EC-LAB for windows v11.62 (software)" "") == ["COVERAGE-LAYOUT"]) "decimals are checked only for a native release"

end MpsLintTests
