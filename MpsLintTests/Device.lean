import MpsLintTests.Support

namespace MpsLintTests

open MpsLint

private def fixture (stem : String) : IO String :=
  IO.FS.readFile (System.FilePath.mk "dataset" / "vmp300" / (stem ++ ".mps"))

private def asVmp3 (src : String) : String :=
  src.replace "Device : VMP-300" "Device : VMP3"

private def warnings (src : String) := codesOf .warning (parse src.toUTF8)

/-- The fixtures were saved by 11.62; the same file as another release wrote it. -/
private def savedBy (version src : String) : String :=
  src.replace "EC-LAB for windows v11.62 (software)" s!"EC-LAB for windows v{version} (software)"

/-- Device limits as EC-Lab 11.50, 11.62.9 and 11.72.4 applied them to virtual instruments. A VMP3
    lowered EIS frequencies given above 1 MHz to 1 MHz in all three; a VMP-300 lowered those above
    7 MHz to 7 MHz in 11.50 and 11.62.9 and kept them in 11.72.4. -/
def checkDevice : IO Unit := do
  let peis ← fixture "peis"
  check ((parse peis.toUTF8).device == some "VMP-300") "fixture device"
  let fi (value unit : String) :=
    changed (changed peis "fi" ["100.000"] [value]) "unit fi" ["kHz"] [unit]
  for (value, unit) in [("1.000", "MHz"), ("1000.000", "kHz"), ("1000000", "Hz"), ("1e6", "Hz"),
      ("0,001", "GHz"), ("100.000", "kHz"), ("0.9999999", "MHz")] do
    check (warnings (asVmp3 (fi value unit)) == []) s!"VMP3 fi {value} {unit} is within 1 MHz"
  for (value, unit) in [("1.500", "MHz"), ("7.000", "MHz"), ("10.000", "MHz"), ("1001.000", "kHz"),
      ("1.0000001", "MHz"), ("1e+7", "Hz"), ("0.0015", "GHz"), ("2,0", "MHz")] do
    check (warnings (asVmp3 (fi value unit)) == ["EIS-FREQ-MAX"]) s!"VMP3 fi {value} {unit} exceeds 1 MHz"
  check (warnings (fi "1.500" "MHz") == []) "the 1 MHz ceiling applies to the VMP3 only"
  for (value, unit) in [("7.000", "MHz"), ("7000.000", "kHz"), ("7e6", "Hz"), ("6.9999999", "MHz"),
      ("0,007", "GHz")] do
    check (warnings (fi value unit) == []) s!"VMP-300 fi {value} {unit} is within 7 MHz"
  for (value, unit) in [("7.500", "MHz"), ("10.000", "MHz"), ("7.0000001", "MHz"), ("7001", "kHz"),
      ("8e6", "Hz"), ("70", "MHz")] do
    check (warnings (fi value unit) == ["EIS-FREQ-MAX"]) s!"VMP-300 fi {value} {unit} exceeds 7 MHz in 11.62"
  check (warnings (savedBy "11.50" (fi "7.500" "MHz")) == ["EIS-FREQ-MAX"]) "VMP-300 7 MHz in 11.50"
  for value in ["7.500", "10.000"] do
    check (warnings (savedBy "11.72.4" (fi value "MHz")) == []) s!"11.72.4 kept VMP-300 fi {value} MHz"
  check (warnings (savedBy "11.40" (fi "10.000" "MHz")) == []) "releases not probed have no VMP-300 ceiling"
  check (warnings (savedBy "11.72.4" (asVmp3 (fi "1.500" "MHz"))) == ["EIS-FREQ-MAX"])
    "the VMP3 ceiling holds in 11.72"
  check (warnings ((fi "7.500" "MHz").replace "Device : VMP-300" "Device : VMP-3e") == [])
    "other models are not assumed to share the VMP3 ceiling"
  check (warnings (asVmp3 (fi "abc" "MHz")) == []) "an unreadable frequency is left to MPS-QUANTITY"
  check (codesOf .error (parse (asVmp3 (fi "1.500" "MHz")).toUTF8) == []) "the ceiling is a warning"
  let ff := changed (changed peis "ff" ["1.000"] ["1.500"]) "unit ff" ["Hz"] ["MHz"]
  check (warnings (asVmp3 ff) == ["EIS-FREQ-MAX"]) "VMP3 final frequency"

  let geis ← fixture "geis"
  let geisFi := changed (changed geis "fi" ["10.000"] ["1.500"]) "unit fi" ["kHz"] ["MHz"]
  check (warnings (asVmp3 geisFi) == ["EIS-FREQ-MAX"]) "VMP3 GEIS initial frequency"
  let geisFast := changed (changed geis "fi" ["10.000"] ["7.500"]) "unit fi" ["kHz"] ["MHz"]
  check (warnings geisFast == ["EIS-FREQ-MAX"]) "VMP-300 GEIS 7.5 MHz in 11.62"
  check (warnings (savedBy "11.72.4" geisFast) == []) "VMP-300 GEIS 7.5 MHz in 11.72"

  let mb ← fixture "mb"
  let start := changed (changed mb "ctrl2_val" ["3.600","100.000"] ["3.600","1.500"])
    "ctrl2_val_unit" ["V","kHz"] ["V","MHz"]
  check (warnings (asVmp3 start) == ["EIS-FREQ-MAX"]) "VMP3 MB PEIS initial frequency"
  check (warnings start == []) "VMP-300 MB PEIS initial frequency"
  let fast := changed (changed mb "ctrl2_val" ["3.600","100.000"] ["3.600","7.500"])
    "ctrl2_val_unit" ["V","kHz"] ["V","MHz"]
  check (warnings fast == ["EIS-FREQ-MAX"]) "VMP-300 MB PEIS 7.5 MHz in 11.62"
  check (warnings (savedBy "11.72.4" fast) == []) "VMP-300 MB PEIS 7.5 MHz in 11.72"
  let stop := changed (changed mb "ctrl3_val" ["0.020","1.000"] ["0.020","2.000"])
    "ctrl3_val_unit" ["mA","Hz"] ["mA","MHz"]
  check (warnings (asVmp3 stop) == ["EIS-FREQ-MAX"]) "VMP3 MB PEIS final frequency"
  let cccv := changed mb "ctrl2_val" ["3.600","100.000"] ["3600.000","100.000"]
  check (warnings (asVmp3 cccv) == []) "CC-CV columns hold no frequency"

  -- EC-Lab 11.72.4 replaced a bandwidth above 7 (VMP3) or 9 (VMP-300) with that maximum,
  -- and the VMP3's missing 100 nA and 10 nA ranges with 10 mA.
  let cp ← fixture "cp"
  let bandwidth (n : String) := changed cp "Bandwidth" ["5"] [n]
  check (warnings (asVmp3 (bandwidth "7")) == []) "VMP3 bandwidth 7"
  for n in ["8", "9", "10"] do
    check (warnings (asVmp3 (bandwidth n)) == ["DEVICE-BANDWIDTH"]) s!"VMP3 bandwidth {n}"
  for n in ["8", "9"] do
    check (warnings (bandwidth n) == []) s!"VMP-300 bandwidth {n}"
  check (warnings (bandwidth "10") == ["DEVICE-BANDWIDTH"]) "VMP-300 bandwidth 10"
  check (warnings ((bandwidth "10").replace "Device : VMP-300" "Device : SP-300") == [])
    "devices without a profile"
  let range (r : String) := changed cp "I Range" ["1 mA"] [r]
  for r in ["100 nA", "10 nA"] do
    check (warnings (asVmp3 (range r)) == ["DEVICE-I-RANGE"]) s!"VMP3 I Range {r}"
    check (warnings (range r) == []) s!"VMP-300 I Range {r}"
  for r in ["1 A", "100 mA", "10 uA"] do
    check (warnings (asVmp3 (range r)) == []) s!"VMP3 I Range {r}"
  let mg ← fixture "mg"
  let mgBandwidth := changed mg "Bandwidth" ["5","5","5"] ["5","8","9"]
  check (warnings (asVmp3 mgBandwidth) == ["DEVICE-BANDWIDTH", "DEVICE-BANDWIDTH"]) "VMP3 MG columns"
  let mbRange := changed mb "I Range" ["1 mA","1 mA"] ["1 mA","100 nA"]
  check (warnings (asVmp3 mbRange) == ["DEVICE-I-RANGE"]) "VMP3 MB column"

end MpsLintTests
