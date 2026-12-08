import MpsLint.Rules.Device
import MpsLint.Rules.Sequences

namespace MpsLint.Rules

private def checkNativeUnit (release : String) (t : Technique) (key : String) (col : Nat)
    (units : List String) (code : String) : Checks Unit := do
  let some row := t.row? key | return
  let some unit := row.cells[col]? | return
  if !unit.isEmpty && !units.contains unit then
    warn row.line code s!"{key} '{unit}' at Ns {col} is outside the EC-Lab {release} choices ({String.intercalate ", " units}); check the imported unit"

/-- Limit types EC-Lab 11.72.4 kept as written. It saved Q as |Q| and an unknown type as Time. -/
private def limitTypes : List String := ["Time", "Ewe", "Ece", "Ewe-Ece", "I", "|I|", "|Q|", "Power"]

/-- Limit actions EC-Lab 11.72.4 kept. It saved Stop experiment and Stop technique as Stop, and
    End technique, End experiment, Next technique and unknown names as Next sequence. -/
private def limitActions : List String := ["Next sequence", "Goto sequence", "Stop"]

/-- Control types EC-Lab 11.72.4 kept. It saved CA, OCV, CC-CV-CV and unknown names as CC. -/
private def controlTypes : List String := ["CC", "CV", "CC-CV", "Rest", "CP", "CR", "PEIS", "GEIS", "Loop"]

/-- Recording types EC-Lab 11.72.4 kept. It saved an unknown name as Time. -/
private def recordTypes : List String := ["Time", "Ewe"]

private def isChargeUnit (s : String) : Bool :=
  ["A.h", "mA.h", "uA.h", "µA.h", "μA.h", "nA.h", "C", "mC", "uC", "µC", "μC"].contains s

/-- Units of the quantity a limit or record type measures, with an example for messages. EC-Lab 11.72.4
    kept the number and replaced a unit of another quantity: V on |I| became mA, mAh on |Q| became mA.h. -/
private def unitFamily? : String → Option (String × (String → Bool))
  | "Ewe" | "Ece" | "Ewe-Ece" => some ("V or mV", (["V", "mV"].contains ·))
  | "I" | "|I|" => some ("a current unit such as mA", isCurrentUnit)
  | "|Q|" => some ("a charge unit such as mA.h", isChargeUnit)
  | _ => none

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
      if let some release := native then
        let line := (t.row? (stem ++ "_type")).get!.line
        if kind == "lim" && ty == "Q" then
          warn line "MB-LIMIT-TYPE" s!"EC-Lab {release} saves limit type Q as |Q| at Ns {col}"
        else if kind == "lim" && !limitTypes.contains ty then
          uncovered line "COVERAGE-MB-LIMIT"
            s!"limit type '{ty}' at Ns {col} is not one EC-Lab {release} kept in probes ({String.intercalate ", " limitTypes}); it saved unknown types as Time"
        else if kind == "rec" && !recordTypes.contains ty then
          if limitTypes.contains ty || ty == "Q" then
            uncovered line "COVERAGE-MB-RECORD"
              s!"record type '{ty}' at Ns {col} is not one EC-Lab {release} kept in probes ({String.intercalate ", " recordTypes})"
          else
            warn line "MB-RECORD-TYPE" s!"EC-Lab {release} saves record type '{ty}' as Time at Ns {col}"
        if let some (expected, accepts) := unitFamily? ty then
          if let some unitRow := t.row? (stem ++ "_value_unit") then
            if let some unit := unitRow.cells[col]? then
              unless unit.isEmpty || accepts unit do
                warn unitRow.line "MB-LIMIT-UNIT"
                  s!"EC-Lab {release} keeps the number and replaces unit '{unit}' of the {ty} {if kind == "lim" then "limit" else "record"} at Ns {col}; write {expected}"
        checkThreeDecimals release t (stem ++ "_value") col
        if kind == "lim" then
          if let some compRow := t.row? (stem ++ "_comp") then
            if let some comp := compRow.cells[col]? then
              if ty == "Time" then
                unless comp == ">" do
                  report compRow.line "MB-TIME-COMP"
                    s!"EC-Lab {release} rejects comparison '{comp}' on a Time limit at Ns {col}: only '>' is allowed with time limits"
              else unless comp == "<" || comp == ">" do
                warn compRow.line "MB-COMP"
                  s!"EC-Lab {release} saves comparison '{comp}' of the {ty} limit at Ns {col} as '<'; write < or >"
      if ["Time", "Ewe", "Ece", "Ewe-Ece", "I", "|I|"].contains ty then
        quantity t (stem ++ "_value") (stem ++ "_value_unit") col
          (positive := kind == "lim" && ty == "Time")
        if let some release := native then
          if kind == "lim" && ty == "Time" then
            checkNativeUnit release t (stem ++ "_value_unit") col ["d", "h", "mn", "s", "ms"] "MB-TIME-UNIT"
    if kind == "lim" then
      let action ← requiredCell t (stem ++ "_action") col
      if let some release := native then
        if let some name := action then
          unless limitActions.contains name || name == "Stop experiment" || name == "Stop technique" do
            warn (t.row? (stem ++ "_action")).get!.line "MB-ACTION"
              s!"EC-Lab {release} saves limit action '{name}' as Next sequence at Ns {col}; use Next sequence, Goto sequence or Stop"
      if action.map (·.toLower) == some "goto sequence" then
        sequenceTarget t (stem ++ "_seq") col size

/-- EC-Lab takes an MB current's direction from charge/discharge: it re-saved -0.100 mA with Discharge as
    0.100 mA and kept -0.200 mA with Charge, whose direction is then ambiguous. -/
private def checkCurrentSign (t : Technique) (col : Nat) (native : Option String) : Checks Unit := do
  let some release := native | return
  unless t.cell? "Apply I/C" col == some "I" do return
  let some row := t.row? "ctrl1_val" | return
  if ((row.cells[col]?).bind decimalSign?) == some (-1) then
    warn row.line "MB-SIGN"
      s!"EC-Lab {release} takes the current direction from charge/discharge; write a positive ctrl1_val at Ns {col} and select Charge or Discharge"

/-- EC-Lab 11.50 saved a charge/discharge other than Charge or Discharge (`charge`, `Plating`) as Discharge. -/
private def checkDirection (t : Technique) (col : Nat) (native : Option String) : Checks Unit := do
  let some release := native | return
  let some row := t.row? "charge/discharge" | return
  let some value := row.cells[col]? | return
  unless value == "Charge" || value == "Discharge" do
    warn row.line "MB-DIRECTION"
      s!"EC-Lab {release} saves charge/discharge '{value}' at Ns {col} as Discharge; write Charge or Discharge"

/-- EC-Lab 11.72.4 filled a blank CC `ctrl1_val_vs` with <None> in some sequences and Ictrl in others,
    and noted for every Ictrl it loaded "it will not be possible to apply I vs. Ictrl on line N". It
    kept an explicit <None> without a note. It saved a blank CV `ctrl1_val_vs` as Eoc. -/
private def checkControlReference (t : Technique) (col : Nat) (mode : String) (native : Option String) :
    Checks Unit := do
  let some release := native | return
  let some row := t.row? "ctrl1_val_vs" | return
  let value := (row.cells[col]?).getD ""
  if mode == "CC" then
    if value.isEmpty then
      warn row.line "MB-CC-REFERENCE"
        s!"EC-Lab {release} fills a blank CC ctrl1_val_vs at Ns {col} with <None> or Ictrl depending on the sequence; write <None> for an absolute current"
    else if value == "Ictrl" then
      warn row.line "MB-CC-REFERENCE"
        s!"EC-Lab {release} notes that it cannot apply I vs. Ictrl at Ns {col}; write <None> for an absolute current"
    else checkReference release row.line s!"MB ctrl1_val_vs (Ns {col})" value currentReferences
  else if mode == "CV" then
    if value.isEmpty then
      warn row.line "VS-REFERENCE"
        s!"EC-Lab {release} saves a blank CV ctrl1_val_vs at Ns {col} as Eoc; write Ref for a potential against the reference electrode or Eoc for one against the rest potential"
    else checkReference release row.line s!"MB ctrl1_val_vs (Ns {col})" value potentialReferences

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
    | some "CC-CV" =>
      checkCcCv t col
      checkCurrentSign t col native
      checkDirection t col native
    | some "CV" =>
      quantity t "ctrl1_val" "ctrl1_val_unit" col
      checkControlReference t col "CV" native
    | some "CC" =>
      -- In C-rate mode the current is defined relative to capacity.
      let basis ← requiredCell t "Apply I/C" col
      -- EC-Lab 11.50 saved an unknown current unit (`xA`) as mA and kept the number.
      if basis == some "I" then
        numberCell t "ctrl1_val" col
        requiredUnit t "ctrl1_val_unit" col "MB-UNIT" isCurrentUnit
      checkCurrentSign t col native
      checkDirection t col native
      checkControlReference t col "CC" native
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
      match native with
      | some release =>
        if controlTypes.contains other then
          uncovered (t.row? "ctrl_type").get!.line "COVERAGE-MB-MODE"
            s!"control values of {other} are not checked at Ns {col}"
        else
          warn (t.row? "ctrl_type").get!.line "MB-MODE"
            s!"EC-Lab {release} saves control type '{other}' as CC at Ns {col}; it kept {String.intercalate ", " controlTypes}"
      | none =>
        uncovered (t.row? "ctrl_type").get!.line "COVERAGE-MB-MODE"
          s!"control values of {other} are not checked at Ns {col}"
    if let some release := native then
      for key in ["ctrl1_val", "ctrl2_val", "ctrl3_val"] do checkThreeDecimals release t key col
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
