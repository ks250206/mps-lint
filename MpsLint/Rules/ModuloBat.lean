import MpsLint.Rules.Sequences

namespace MpsLint.Rules

/-- Limits and recording conditions are enabled independently in each MB column. -/
private def checkSlots (t : Technique) (col size : Nat) (kind : String) : Checks Unit := do
  let countKey := kind ++ "_nb"
  let some count ← natural t countKey col | return
  if count > 3 then
    report (t.row? countKey).get!.line "MB-SLOTS" s!"{countKey} exceeds three at Ns {col}"
    return
  for slot in [1:count+1] do
    let stem := kind ++ toString slot
    let slotType ← requiredCell t (stem ++ "_type") col
    if let some ty := slotType then
      if ["Time", "Ewe", "I"].contains ty then
        quantity t (stem ++ "_value") (stem ++ "_value_unit") col
    if kind == "lim" then
      let action ← requiredCell t (stem ++ "_action") col
      if action.map (·.toLower) == some "goto sequence" then
        sequenceTarget t (stem ++ "_seq") col size

private def checkColumns (t : Technique) (size : Nat) : Checks Unit := do
  for col in [:size] do
    let mode ← requiredCell t "ctrl_type" col
    match mode with
    | some "Loop" =>
      discard <| natural t "ctrl_repeat" col
      sequenceTarget t "ctrl_seq" col size (backward := true)
    | some "CV" => quantity t "ctrl1_val" "ctrl1_val_unit" col
    | some "CC" =>
      -- In C-rate mode the current is defined relative to capacity.
      let basis ← requiredCell t "Apply I/C" col
      if basis == some "I" then quantity t "ctrl1_val" "ctrl1_val_unit" col
    | some "PEIS" =>
      quantity t "ctrl1_val" "ctrl1_val_unit" col
      for idx in [2, 3] do
        let key := s!"ctrl{idx}_val"
        quantity t key (key ++ "_unit") col (positive := true)
    | _ => pure ()
    checkSlots t col size "lim"
    checkSlots t col size "rec"

def checkModuloBat (t : Technique) : Checks Unit := do
  -- Each MB parameter identifies one row across all sequences.
  let mut seen : Std.HashSet String := {}
  for row in t.rows do
    if seen.contains row.key && row.key != "Ns" then
      report row.line "MB-DUPLICATE" s!"duplicate MB row {row.key}"
    seen := seen.insert row.key
  if let some size := t.sequenceCount? then checkColumns t size
  else report t.line "MB-NS" "Modulo Bat without Ns must have a single column of parameters"

end MpsLint.Rules
