import MpsLintTests.Support

namespace MpsLintTests

open MpsLint

private def mbRows := [
  row "Ns" ["0", "1", "2"], row "ctrl_type" ["CC", "Rest", "Loop"],
  row "ctrl_seq" ["", "", "0"], row "ctrl_repeat" ["", "", "7"],
  row "lim_nb" ["2", "0", "0"], row "rec_nb" ["1", "0", "0"],
  row "lim1_type" ["Time", "", ""], row "lim1_action" ["Next sequence", "", ""],
  row "lim1_value" ["+2.5e1", "", ""], row "lim1_value_unit" ["s", "", ""],
  row "lim2_type" ["Ewe", "", ""], row "lim2_action" ["Goto sequence", "", ""],
  row "lim2_seq" ["2", "888", ""], row "lim2_value" ["1,25", "", ""],
  row "lim2_value_unit" ["V", "", ""], row "rec1_type" ["Time", "", ""],
  row "rec1_value" ["0.5", "", ""], row "rec1_value_unit" ["s", "", ""],
  row "Apply I/C" ["I", "", ""], row "ctrl1_val" ["-3", "", ""], row "ctrl1_val_unit" ["mA", "", ""]]

private def mb := syntheticFile "Modulo Bat" mbRows

private def checkImplicitMb : IO Unit := do
  let rows := [row "ctrl_type" ["Rest"], row "lim_nb" ["1"], row "rec_nb" ["0"],
    row "lim1_type" ["Time"], row "lim1_value" ["41"], row "lim1_value_unit" ["s"],
    row "lim1_action" ["Goto sequence"], row "lim1_seq" ["0"], field "unused"]
  let src := syntheticFile "Modulo Bat" rows
  checkCodes "implicit Ns 0" src []
  let t := (parse src.toUTF8).techniques[0]!
  check (t.sequenceCount? == some 1 && (t.row? "Ns").isNone) "inferred size without inventing a source row"
  let badTarget := changed src "lim1_seq" ["0"] ["1"]
  checkCodes "reference outside implicit Ns 0" badTarget ["MPS-SEQ-TARGET"]
  checkCodes "active limit rules in implicit column"
    (changed src "lim1_value" ["41"] ["oops"]) ["MPS-QUANTITY"]
  checkCodes "implicit column with missing required parameter"
    (syntheticFile "Modulo Bat" [row "lim_nb" ["0"], row "rec_nb" ["0"]]) ["MPS-REQUIRED"]
  for extra in [row "other" ["x","y"], row "other" ["x",""]] do
    checkCodes "ambiguous headerless width" (src ++ "\n" ++ extra) ["MB-NS"]
  checkCodes "missing Ns from a multicolumn table" (syntheticFile "Modulo Bat" mbRows.tail!) ["MB-NS"]

private def checkCcCv : IO Unit := do
  let src := syntheticFile "Modulo Bat" [row "Ns" ["0","1"], row "ctrl_type" ["CC-CV","PEIS"],
    row "Apply I/C" ["I",""], row "ctrl1_val" ["0.4","7"], row "ctrl1_val_unit" ["mA","mV"],
    row "ctrl2_val" ["3.6","2"], row "ctrl2_val_unit" ["V","kHz"],
    row "ctrl3_val" ["0.02","1"], row "ctrl3_val_unit" ["mA","Hz"],
    row "lim_nb" ["0","0"], row "rec_nb" ["0","0"]]
  checkCodes "CC-CV followed by PEIS" src []
  for (key, before, after, code) in [
    ("ctrl1_val", ["0.4","7"], ["","7"], "MPS-REQUIRED"),
    ("ctrl1_val_unit", ["mA","mV"], ["V","mV"], "MB-UNIT"),
    ("ctrl2_val", ["3.6","2"], ["oops","2"], "MPS-QUANTITY"),
    ("ctrl2_val_unit", ["V","kHz"], ["mA","kHz"], "MB-UNIT"),
    ("ctrl3_val", ["0.02","1"], ["-1","1"], "MPS-QUANTITY"),
    ("ctrl3_val_unit", ["mA","Hz"], ["s","Hz"], "MB-UNIT"),
    ("Apply I/C", ["I",""], ["unknown",""], "MB-BASIS")] do
    checkCodes key (changed src key before after) [code]
  for basis in ["C / N", "C x N"] do
    let rate := changed (changed src "Apply I/C" ["I",""] [basis,""]) "ctrl1_val" ["0.4","7"] ["","7"]
    checkCodes "capacity factor required" rate ["MPS-REQUIRED"]
    checkCodes "positive capacity factor" (rate ++ "\n" ++ row "N" ["1.5",""]) []
    checkCodes "invalid capacity factor" (rate ++ "\n" ++ row "N" ["0",""]) ["MPS-QUANTITY"]

def checkModuloBat : IO Unit := do
  checkCcCv
  checkImplicitMb
  checkCodes "MB table including inactive target" mb []
  checkCodes "active limit target" (changed mb "lim2_seq" ["2","888",""] ["3","888",""]) ["MPS-SEQ-TARGET"]
  checkCodes "MB Loop cannot target itself" (changed mb "ctrl_seq" ["","","0"] ["","","2"]) ["MPS-SEQ-TARGET"]
  checkCodes "repeat must be an integer" (changed mb "ctrl_repeat" ["","","7"] ["","","-1"]) ["MPS-INTEGER"]
  checkCodes "slot cap" (changed mb "rec_nb" ["1","0","0"] ["4","0","0"]) ["MB-SLOTS"]
  checkCodes "per-column active recording" (changed mb "rec_nb" ["1","0","0"] ["1","1","0"]) ["MPS-REQUIRED"]
  checkCodes "third slot" (changed mb "lim_nb" ["2","0","0"] ["3","0","0"]) ["MPS-REQUIRED","MPS-REQUIRED"]
  checkCodes "bad quantity" (changed mb "lim1_value" ["+2.5e1","",""] ["2e+","",""]) ["MPS-QUANTITY"]
  checkCodes "row width" (changed mb "lim2_seq" ["2","888",""] ["2","888"]) ["MPS-WIDTH"]
  checkCodes "sequence order" (changed mb "Ns" ["0","1","2"] ["0","2","1"]) ["MPS-NS","MPS-NS"]
  checkCodes "missing sequence row" (syntheticFile "Modulo Bat" []) ["MB-NS"]
  checkCodes "duplicate MB parameter" (mb ++ "\n" ++ row "rec_nb" ["1","0","0"]) ["MB-DUPLICATE"]
  let linked := (mb.replace "techniques : 1" "techniques : 2") ++ "\nTechnique : 2\nLoop\n" ++
    row "goto Ne" ["1"] ++ "\n" ++ row "nt times" ["4"]
  checkCodes "outer and inner loop" linked []
  checkCodes "external loop uses 1-based technique numbers" (changed linked "goto Ne" ["1"] ["0"]) ["MPS-TECH-TARGET"]
  let mbPeis := syntheticFile "Modulo Bat" [row "Ns" ["0"], row "ctrl_type" ["PEIS"],
    row "ctrl1_val" ["7.5"], row "ctrl1_val_unit" ["mV"], row "ctrl2_val" ["4.1"],
    row "ctrl2_val_unit" ["kHz"], row "ctrl3_val" ["2.3"], row "ctrl3_val_unit" ["Hz"],
    row "lim_nb" ["0"], row "rec_nb" ["0"]]
  checkCodes "MB PEIS" mbPeis []
  checkCodes "MB PEIS negative frequency" (changed mbPeis "ctrl2_val" ["4.1"] ["-4.1"]) ["MPS-QUANTITY"]
  let ds := lint (parse (changed mb "lim2_seq" ["2","888",""] ["9","",""]).toUTF8)
  check (ds.size == 1 && (ds[0]?.map (·.line)) == some 19) "diagnostic line for active target"

end MpsLintTests
