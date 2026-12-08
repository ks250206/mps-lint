import MpsLint.Rules.Fields

namespace MpsLint.Rules

def sequenceTarget (t : Technique) (key : String) (col size : Nat)
    (backward : Bool := false) (allowStop : Bool := false) : Checks Unit := do
  let some dest ← natural t key col | return
  if allowStop && dest == 9999 then return
  if dest >= size || (backward && dest >= col) then
    report (t.row? key).get!.line "MPS-SEQ-TARGET" s!"invalid {key} target for Ns {col}"

def checkSequenceTable (t : Technique) : Checks Unit := do
  let ns := t.row? "Ns"
  if let some header := ns then
    if header.cells.isEmpty then report header.line "MPS-NS" "empty sequence table"
    for i in [:header.cells.size] do
      if header.cells[i]!.toNat? != some i then
        report header.line "MPS-NS" s!"expected Ns {i} in column {i+1}"
    for row in t.rows do
      if row.key == "Ns" && row.line != header.line then
        report row.line "MPS-NS" "duplicate sequence header"
      if row.cells.size != header.cells.size then
        report row.line "MPS-WIDTH" s!"{row.key} has {row.cells.size} columns, expected {header.cells.size}"

end MpsLint.Rules
