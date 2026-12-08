import MpsLint.Rules.Device
import MpsLint.Rules.Sequences

namespace MpsLint.Rules

private def checkNativeUnit (release : String) (t : Technique) (key : String) (col : Nat)
    (units : List String) (code : String) : Checks Unit := do
  let some row := t.row? key | return
  let some unit := row.cells[col]? | return
  if !unit.isEmpty && !units.contains unit then
    warn row.line code s!"{key} '{unit}' at Ns {col} is outside the EC-Lab {release} choices ({String.intercalate ", " units}); check the imported unit"

/-- Limits and recording conditions are enabled independently in each MB column. -/
private def checkSlots (t : Technique) (col size : Nat) (kind : String) (native : Option String) :
    Checks Unit := do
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
          (positive := kind == "lim" && ty == "Time")
        if let some release := native then
          if kind == "lim" && ty == "Time" then
            checkNativeUnit release t (stem ++ "_value_unit") col ["d", "h", "mn", "s", "ms"] "MB-TIME-UNIT"
    if kind == "lim" then
      let action ← requiredCell t (stem ++ "_action") col
      if action.map (·.toLower) == some "goto sequence" then
        sequenceTarget t (stem ++ "_seq") col size

/-- CC-CV current, transition potential and CV cutoff belong to the same MB column. -/
private def checkCcCv (t : Technique) (col : Nat) : Checks Unit := do
  match ← requiredCell t "Apply I/C" col with
  | some "I" =>
    numberCell t "ctrl1_val" col
    requiredUnit t "ctrl1_val_unit" col "MB-UNIT" isCurrentUnit
  | some "C / N" | some "C x N" => numberCell t "N" col (positive := true)
  | some _ => report (t.row? "Apply I/C").get!.line "MB-BASIS" s!"expected I, C / N or C x N at Ns {col}"
  | none => pure ()
  numberCell t "ctrl2_val" col
  requiredUnit t "ctrl2_val_unit" col "MB-UNIT" (["V", "mV"].contains ·)
  if let some cutoff ← requiredCell t "ctrl3_val" col then
    unless (decimalSign? cutoff).any (· ≥ 0) do
      report (t.row? "ctrl3_val").get!.line "MPS-QUANTITY" s!"expected a nonnegative cutoff current at Ns {col}"
  requiredUnit t "ctrl3_val_unit" col "MB-UNIT" isCurrentUnit

private def checkColumns (t : Technique) (size : Nat) (native : Option String) (limit : Option DeviceProfile) :
    Checks Unit := do
  for col in [:size] do
    let mode ← requiredCell t "ctrl_type" col
    match mode with
    | some "Loop" =>
      discard <| natural t "ctrl_repeat" col
      sequenceTarget t "ctrl_seq" col size (backward := true)
    | some "CC-CV" => checkCcCv t col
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
        if let some release := native then
          checkNativeUnit release t (key ++ "_unit") col ["MHz", "kHz", "Hz", "mHz", "uHz"] "MB-PEIS-FREQ-UNIT"
        checkEisCeiling limit t key (key ++ "_unit") col
    -- Rest has no control value. Limits and records are checked below for every mode.
    | some "Rest" | none => pure ()
    | some other =>
      uncovered (t.row? "ctrl_type").get!.line "COVERAGE-MB-MODE"
        s!"control values of {other} are not checked at Ns {col}"
    checkSlots t col size "lim" native
    checkSlots t col size "rec" native

/-- `native`: the release, when its native checks apply. `limit`: the declared device's limits. -/
def checkModuloBat (t : Technique) (native : Option String := none) (limit : Option DeviceProfile := none) :
    Checks Unit := do
  -- Each MB parameter identifies one row across all sequences.
  let mut seen : Std.HashSet String := {}
  for row in t.rows do
    if seen.contains row.key && row.key != "Ns" then
      report row.line "MB-DUPLICATE" s!"duplicate MB row {row.key}"
    seen := seen.insert row.key
  if let some size := t.sequenceCount? then checkColumns t size native limit
  else report t.line "MB-NS" "Modulo Bat without Ns must have a single column of parameters"

end MpsLint.Rules
