import MpsLintTests.Support

namespace MpsLintTests

open MpsLint

private def warnings (name src : String) (codes : List String) : IO Unit :=
  checkWarnings name (parse src.toUTF8) codes

private def checkTechniqueCoverage : IO Unit := do
  warnings "technique with rules" (syntheticFile "Open Circuit Voltage" [row "tR (h:m:s)" ["0:00:01"]]) []
  let extraRow := syntheticFile "Open Circuit Voltage"
    [row "tR (h:m:s)" ["0:00:01"], row "extra parameter" ["value"]]
  warnings "extra row in known technique" extraRow []
  checkCodes "extra row in known technique" extraRow []
  let unknown := syntheticFile "Synthetic" [row "Ns" ["0","1"], row "value" ["1"]]
  warnings "unknown technique" unknown ["COVERAGE-TECHNIQUE"]
  checkCodes "unknown technique keeps structural checks" unknown ["MPS-WIDTH"]
  let variant := syntheticFile "Galvanostatic Cycling with Potential Limitation 2" [row "EM (V)" ["abc"]]
  warnings "GCPL variant is not GCPL" variant ["COVERAGE-TECHNIQUE"]
  checkCodes "GCPL variant values are not interpreted" variant []
  for name in ["Loop", "Wait", "CCCV cycling", "Modular Galvano", "Modular Potentio"] do
    warnings name (syntheticFile name [row "Ns" ["0"], row "value" ["1"]]) []

private def gcpl := syntheticFile "Galvanostatic Cycling with Potential Limitation"
  [row "t1 (h:m:s)" ["0:00:01"], row "EM (V)" ["4.1"], row "EL (V)" ["pass"],
    row "dxM" ["0"], row "delta SoC (%)" ["pass"], row "tR (h:m:s)" ["0:00:00"]]

private def checkLayoutCoverage : IO Unit := do
  warnings "unversioned EC-Lab layout" gcpl ["COVERAGE-LAYOUT"]
  -- The assumed release replaces the coverage warning with its native checks: this partial GCPL lacks
  -- native rows, and its Ns 0 has a duration that EC-Lab sets to 0.
  checkWarnings "assumed EC-Lab layout" (parse gcpl.toUTF8 (some (11, 50))) ["NATIVE-ROWS", "GCPL-NS0"]
  for version in ["11.50", "11.62.9", "11.72.4"] do
    warnings s!"EC-Lab {version} layout" (ecLabVersion version gcpl) ["NATIVE-ROWS", "GCPL-NS0"]
  let noDxM := gcpl.replace (row "dxM" ["0"] ++ "\r\n") ""
  let constructed : Document := {
    techniques := (parse noDxM.toUTF8).techniques, ecLabRelease := some (11, 50) }
  check (codesOf .error constructed == ["GCPL-LAYOUT"]) "explicit release on a constructed document"
  let unsupported := ecLabVersion "11.70" gcpl
  warnings "unsupported EC-Lab release" unsupported ["COVERAGE-LAYOUT"]
  let missingSoc := unsupported.replace (row "delta SoC (%)" ["pass"] ++ "\r\n") ""
  checkCodes "unsupported release skips row order" missingSoc []
  let btLab := gcpl.replace "EC-LAB SETTING FILE" "BT-LAB SETTING FILE"
  warnings "BT-Lab layout" btLab ["COVERAGE-LAYOUT"]
  warnings "invalid header reports no layout coverage" (gcpl.replace "EC-LAB SETTING FILE" "other") []
  warnings "layout coverage only for versioned techniques"
    (syntheticFile "Open Circuit Voltage" [row "tR (h:m:s)" ["0:00:01"]]) []

private def checkModeCoverage : IO Unit := do
  let mb (modes : List String) := ecLabVersion "11.50" <| syntheticFile "Modulo Bat"
    [row "Ns" ["0","1"], row "ctrl_type" modes, row "lim_nb" ["0","0"], row "rec_nb" ["0","0"]]
  warnings "MB rest" (mb ["Rest","Rest"]) []
  checkCodes "MB rest" (mb ["Rest","Rest"]) []
  warnings "MB modes without rules" (mb ["CP","CR"]) ["COVERAGE-MB-MODE", "COVERAGE-MB-MODE"]
  checkCodes "MB modes without rules" (mb ["Rest","CP"]) []

def checkCoverage : IO Unit := do
  checkTechniqueCoverage
  checkLayoutCoverage
  checkModeCoverage

end MpsLintTests
