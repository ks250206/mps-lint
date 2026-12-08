import MpsLintTests.Support

namespace MpsLintTests

open MpsLint

def checkModular : IO Unit := do
  let common := [row "Ns" ["0","1","2"], row "Mode" ["0","1","2"],
    row "tR (h:m:s)" ["0:01:00","",""], row "ts (h:m:s)" ["","0:01:03",""],
    row "nc cycles" ["0","0","4"], row "goto Ns'" ["unused","unused","0"],
    row "I Range" ["Auto","Auto","Auto"], row "Bandwidth" ["5","5","5"]]
  let mg := syntheticFile "Modular Galvano" (common ++ [
    row "Is" ["","-0.51",""], row "unit Is" ["","mA",""], row "Ii" ["","","-2.4"],
    row "unit Ii" ["","","µA"], row "If" ["","","7.8"], row "unit If" ["","","µA"],
    row "dI/dt" ["","","0.3"], row "dunit dI/dt" ["","","mA/s"], row "EL (V)" ["","pass","0.8"]])
  let mp := syntheticFile "Modular Potentio" (common ++ [
    row "Es (V)" ["","-0.24",""], row "Imin" ["","-2",""], row "unit Imin" ["","µA",""],
    row "Imax" ["","p",""], row "Ei (V)" ["","","0"], row "Ef (V)" ["","","-0.76"],
    row "dE/dt" ["","","2.5"], row "dE/dt unit" ["","","mV/mn"]])
  for src in [mg,mp] do
    checkCodes "all modular modes" src []
    checkCodes "BT-Lab modular file" (src.replace "EC-LAB SETTING FILE" "BT-LAB SETTING FILE") []
    checkCodes "invalid Mode" (changed src "Mode" ["0","1","2"] ["3","1","2"]) ["MOD-MODE"]
    checkCodes "bad OCV time" (changed src "tR (h:m:s)" ["0:01:00","",""] ["0:61:00","",""]) ["MPS-DURATION"]
    checkCodes "self loop" (changed src "goto Ns'" ["unused","unused","0"] ["unused","unused","2"]) ["MPS-SEQ-TARGET"]
    checkCodes "inconsistent bandwidth" (changed src "Bandwidth" ["5","5","5"] ["5","5","4"]) ["MOD-SHARED"]
    checkCodes "headerless multicolumn modular file" (src.replace (row "Ns" ["0","1","2"]) "") ["MOD-NS"]
  checkCodes "wrong Galvano current unit" (changed mg "unit Is" ["","mA",""] ["","mV",""]) ["MOD-UNIT"]
  checkCodes "bad initial current" (changed mg "Ii" ["","","-2.4"] ["","","broken"]) ["MPS-QUANTITY"]
  checkCodes "bad voltage limit" (changed mg "EL (V)" ["","pass","0.8"] ["","pass","x"]) ["MPS-QUANTITY"]
  checkCodes "wrong Potentio rate unit" (changed mp "dE/dt unit" ["","","mV/mn"] ["","","mA/mn"]) ["MOD-UNIT"]
  checkCodes "nonpositive potential scan rate" (changed mp "dE/dt" ["","","2.5"] ["","","0"]) ["MPS-QUANTITY"]
  checkCodes "invalid Potentio setpoint" (changed mp "Es (V)" ["","-0.24",""] ["","pass",""]) ["MPS-QUANTITY"]
  checkCodes "numeric current limit needs unit" (changed mp "Imax" ["","p",""] ["","0.8",""]) ["MPS-REQUIRED"]
  let single := syntheticFile "Modular Potentio"
    [row "Mode" ["0"], row "tR (h:m:s)" ["0:03:00"], row "nc cycles" ["0"]]
  checkCodes "headerless scalar modular sequence" single []
  checkCodes "BT header still validates body" ((changed single "Mode" ["0"] ["5"]).replace
    "EC-LAB SETTING FILE" "BT-LAB SETTING FILE") ["MOD-MODE"]
  checkCodes "invalid BT header" (single.replace "EC-LAB SETTING FILE" "BT-LAB SETTING") ["MPS-HEADER"]

end MpsLintTests
