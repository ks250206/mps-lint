import MpsLintTests.Support

namespace MpsLintTests

open MpsLint

def checkNonMb : IO Unit := do
  for (tech, key) in [("Open Circuit Voltage", "tR (h:m:s)"),
      ("Chronopotentiometry", "ts (h:m:s)"), ("Chronoamperometry / Chronocoulometry", "ti (h:m:s)")] do
    let src := syntheticFile tech [row key ["49:03:24.25"]]
    checkCodes tech src []
    checkCodes tech (changed src key ["49:03:24.25"] ["1:60:00"]) ["MPS-DURATION"]
  for tech in ["Tafel Plot", "Linear Sweep Voltammetry", "Cyclic Voltammetry"] do
    let src := syntheticFile tech [row "dE/dt" ["3.75"], row "dE/dt unit" ["mV/s"]]
    checkCodes tech src []
    checkCodes tech (changed src "dE/dt" ["3.75"] ["0"]) ["MPS-QUANTITY"]
  let bcd := syntheticFile "Battery Capacity Determination"
    [row "Set I/C" ["I"], row "Is1" ["+0.2"], row "unit Is1" ["mA"],
     row "I1 sign" ["> 0"], row "t1 (h:m:s)" ["02:00:00"],
     row "EM1 (V)" ["1.75"], row "EM2 (V)" ["-0.74"], row "Charge/Discharge" ["1"],
     row "Set I/C" ["I"], row "Is2" ["-0.2"], row "unit Is2" ["mA"], row "I2 sign" ["< 0"]]
  checkCodes "BCD" bcd []
  checkCodes "BCD invalid potential" (changed bcd "EM2 (V)" ["-0.74"] ["-x"]) ["MPS-QUANTITY"]
  checkCodes "BCD two charges even with same rate checked" (changed bcd "Is2" ["-0.2"] ["0.2"])
    ["BCD-DIRECTION"]
  checkCodes "BCD two discharges" (changed bcd "Is1" ["+0.2"] ["-0.3"]) ["BCD-DIRECTION"]
  let mixed := bcd.replace (row "Set I/C" ["I"] ++ "\r\n" ++ row "Is2" ["-0.2"])
    (row "Set I/C" ["C / N"] ++ "\r\n" ++ row "N2" ["4"] ++ "\r\n" ++ row "Is2" ["+0.2"])
  checkCodes "BCD mixed bases ignore inactive stored current" mixed []
  checkCodes "BCD mixed bases with same direction"
    (changed mixed "I2 sign" ["< 0"] ["> 0"]) ["BCD-DIRECTION"]
  let wait := (syntheticFile "Open Circuit Voltage" [row "tR (h:m:s)" ["01:03:00"]]).replace
    "techniques : 1" "techniques : 2" ++ "\nTechnique : 2\nWait\n" ++
    String.intercalate "\n" [row "select" ["1"], row "td (h:m:s)" ["0:01:43,25"],
      row "from" ["1"], row "tech. num." ["1"]]
  checkCodes "Wait with reference" wait []
  checkCodes "Wait future reference" (changed wait "tech. num." ["1"] ["3"]) ["MPS-TECH-TARGET"]
  checkCodes "Wait duration seconds" (changed wait "td (h:m:s)" ["0:01:43,25"] ["0:01:60"]) ["MPS-DURATION"]
  let cccv := syntheticFile "CCCV cycling" [row "Ns" ["0","1"],
    row "Apply" ["0","1"], row "Hold" ["0","0"], row "Rest" ["1","0"],
    row "Rest_Nb_L" ["1",""], row "Rest_L1_Typ" ["Time",""], row "Rest_L1_Val" ["17",""],
    row "Rest_L1_Unit" ["s",""], row "Rest_L1_Comp" [">",""], row "Rest_Nb_R" ["0",""],
    row "App_NbL" ["","0"], row "App_Nb_R" ["","1"], row "App_R1_Typ" ["","Ewe"],
    row "App_R1_Val" ["","0.19"], row "App_R1_Unit" ["","V"], row "Glob_Nb_L" ["0","0"],
    row "go back" ["0","1"], row "nc" ["","2"], row "Ns'" ["","0"]]
  checkCodes "CCCV enabled stages and return" cccv []
  checkCodes "CCCV slot cap" (changed cccv "Glob_Nb_L" ["0","0"] ["5","0"]) ["CCCV-SLOTS"]
  checkCodes "CCCV active record" (changed cccv "App_R1_Val" ["","0.19"] ["","x"]) ["MPS-QUANTITY"]
  checkCodes "CCCV bad sequence target" (changed cccv "Ns'" ["","0"] ["","2"]) ["MPS-SEQ-TARGET"]
  checkCodes "CCCV disabled branch" (changed (changed cccv "nc" ["","2"] ["","0"])
    "Ns'" ["","0"] ["","22"]) []
  let geis := syntheticFile "Galvano Electrochemical Impedance Spectroscopy"
    [row "fi" ["23"], row "unit fi" ["Hz"], row "ff" ["1.3"], row "unit ff" ["kHz"],
      row "goto Ns'" ["0"], row "nc cycles" ["3"]]
  checkCodes "GEIS" geis []
  checkCodes "GEIS invalid frequency unit" (changed geis "unit fi" ["Hz"] ["V"]) ["EIS-UNIT"]
  checkCodes "GEIS bad sequence target" (changed geis "goto Ns'" ["0"] ["3"]) ["MPS-SEQ-TARGET"]
  checkCodes "empty external application" (syntheticFile "External Application" [row "App Name" [""]])
    ["MPS-REQUIRED"]
  let gcpl := syntheticFile "Galvanostatic Cycling with Potential Limitation"
    [row "Ns" ["0","1"], row "goto Ns'" ["83","9999"], row "nc cycles" ["0","4"],
      row "t1 (h:m:s)" ["2:05:25", "0:00:29"], row "EM (V)" ["0","3.55"],
      row "EL (V)" ["pass","3.4"], row "dxM" ["0","0"], row "delta SoC (%)" ["pass","pass"],
      row "tR (h:m:s)" ["0:01:00","0:00:00"]]
  checkCodes "disabled target and GCPL stop sentinel" gcpl []
  checkCodes "GCPL cannot serialize pass as EM at Ns 0"
    (changed gcpl "EM (V)" ["0","3.55"] ["pass","3.55"]) ["MPS-QUANTITY"]
  checkCodes "GCPL invalid EL" (changed gcpl "EL (V)" ["pass","3.4"] ["pass","typo"]) ["MPS-QUANTITY"]
  let missingSoc := gcpl.replace (row "delta SoC (%)" ["pass","pass"] ++ "\r\n") ""
  checkCodes "unversioned historical GCPL layout" missingSoc []
  for version in ["11.50", "11.62.9"] do
    checkCodes "GCPL missing versioned SoC row" (ecLabVersion version missingSoc) ["GCPL-LAYOUT"]
    checkCodes "GCPL versioned SoC row" (ecLabVersion version gcpl) []
  checkCodes "active GCPL target" (changed gcpl "goto Ns'" ["83","9999"] ["83","2"]) ["MPS-SEQ-TARGET"]
  let peis := syntheticFile "Potentio Electrochemical Impedance Spectroscopy"
    [row "fi" ["4e-12"], row "unit fi" ["Hz"], row "ff" ["20"], row "unit ff" ["kHz"]]
  checkCodes "ascending PEIS sweep" peis []
  checkCodes "zero frequency" (changed peis "ff" ["20"] ["-0.0e5"]) ["MPS-QUANTITY"]

end MpsLintTests
