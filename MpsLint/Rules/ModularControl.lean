import MpsLint.Rules.Sequences

namespace MpsLint.Rules

private def isCurrentUnit (s : String) : Bool :=
  ["A", "mA", "µA", "μA", "uA", "nA", "pA", "fA"].contains s

private def isRateUnit (numerator : String → Bool) (s : String) : Bool :=
  match s.splitOn "/" with
  | [unit, time] => numerator unit && ["ms", "s", "mn", "min", "h"].contains time
  | _ => false

private def modularUnit (t : Technique) (key : String) (col : Nat)
    (accept : String → Bool) : Checks Unit := do
  if let some unit ← requiredCell t key col then
    unless accept unit do
      report (t.row? key).get!.line "MOD-UNIT" s!"invalid {key} for Ns {col}"

/-- EC-Lab serializes a disabled current or voltage limit as "pass". -/
private def modularLimit (t : Technique) (key : String) (col : Nat) (current : Bool) : Checks Unit := do
  let some value ← requiredCell t key col | return
  if ["pass", "p"].contains value.toLower then return
  if (decimalSign? value).isNone then
    report (t.row? key).get!.line "MPS-QUANTITY" s!"{key} needs a number or pass at Ns {col}"
  if current then modularUnit t ("unit " ++ key) col isCurrentUnit

private def modularCurrent (t : Technique) (key : String) (col : Nat) : Checks Unit := do
  numberCell t key col
  modularUnit t ("unit " ++ key) col isCurrentUnit

def checkModularControl (t : Technique) : Checks Unit := do
  let some size := t.sequenceCount? | do
    report t.line "MOD-NS" "missing sequence table or ambiguous headerless width"
    return
  let galvano := t.name == "Modular Galvano"
  for col in [:size] do
    match ← natural t "Mode" col with
    | some 0 => duration t "tR (h:m:s)" col
    | some 1 =>
      duration t "ts (h:m:s)" col
      if galvano then
        modularCurrent t "Is" col
        modularLimit t "EL (V)" col false
      else
        numberCell t "Es (V)" col
        for key in ["Imin", "Imax"] do modularLimit t key col true
    | some 2 =>
      if galvano then
        numberCell t "dI/dt" col (positive := true)
        modularUnit t "dunit dI/dt" col (isRateUnit isCurrentUnit)
        for key in ["Ii", "If"] do modularCurrent t key col
        modularLimit t "EL (V)" col false
      else
        numberCell t "dE/dt" col (positive := true)
        modularUnit t "dE/dt unit" col (isRateUnit (["V", "mV", "µV", "μV", "uV"].contains ·))
        for key in ["Ei (V)", "Ef (V)"] do numberCell t key col
    | some _ => report (t.row? "Mode").get!.line "MOD-MODE" s!"expected Mode 0, 1 or 2 at Ns {col}"
    | none => pure ()
    if (← natural t "nc cycles" col).any (· > 0) then
      sequenceTarget t "goto Ns'" col size (backward := true)
  -- The manual specifies one acquisition range and bandwidth for the whole table.
  for key in ["I Range", "Bandwidth"] do
    if let some row := t.row? key then
      if let some first := row.cells[0]? then
        if row.cells.any (· != first) then
          report row.line "MOD-SHARED" s!"{key} must be the same across all sequences"

end MpsLint.Rules
