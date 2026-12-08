import MpsLint.Rules.Device
import MpsLint.Rules.Sequences

namespace MpsLint.Rules

private def peis := "Potentio Electrochemical Impedance Spectroscopy"
private def geis := "Galvano Electrochemical Impedance Spectroscopy"

/-- In absolute-current mode the sign is stored in Is itself. Each BCD leg has
    its own Set I/C row; the separate sign selector applies to capacity rates. -/
private def bcdDirection (t : Technique) (basis : Row) (leg col : Nat) :
    Checks (Option (Int × Nat)) := do
  match basis.cells[col]? with
  | some "I" =>
    let key := s!"Is{leg}"
    let value ← requiredCell t key col
    requiredUnit t ("unit " ++ key) col "BCD-UNIT" isCurrentUnit
    let some value := value | return none
    let line := (t.row? key).get!.line
    if let some sign := decimalSign? value then
      if sign != 0 then return some (sign, line)
    report line "BCD-CURRENT" s!"{key} needs a nonzero signed current (column {col+1})"
  | some "C x N" | some "C / N" =>
    numberCell t s!"N{leg}" col (positive := true)
    let key := s!"I{leg} sign"
    let some sign ← requiredCell t key col | return none
    let line := (t.row? key).get!.line
    if sign == "> 0" then return some (1, line)
    if sign == "< 0" then return some (-1, line)
    report line "BCD-DIRECTION" s!"{key} needs > 0 or < 0 (column {col+1})"
  | _ => report basis.line "BCD-BASIS" s!"invalid Set I/C for leg {leg} (column {col+1})"
  return none

private def checkBcdDirections (t : Technique) (col : Nat) : Checks Unit := do
  let #[first, second] := t.rows.filter (·.key == "Set I/C") |
    report t.line "BCD-BASIS" "expected a Set I/C row for each of the two BCD legs"
  let a ← bcdDirection t first 1 col
  let b ← bcdDirection t second 2 col
  if let some (firstSign, _) := a then
    if let some (secondSign, line) := b then
      if firstSign == secondSign then
        report line "BCD-DIRECTION" s!"the two BCD currents must have opposite directions (column {col+1})"

private def checkGcplRestInterval (release : String) (t : Technique) (col : Nat) : Checks Unit := do
  unless t.cell? "Set I/C" col == some "I" &&
      (t.cell? "Is" col).bind decimalSign? == some 0 &&
      (t.cell? "t1 (h:m:s)" col).bind durationIsZero? == some true &&
      (t.cell? "tM (h:m:s)" col).bind durationIsZero? == some true &&
      (t.cell? "tR (h:m:s)" col).bind durationIsZero? == some false do return
  if let some row := t.row? "dt1 (s)" then
    if ((row.cells[col]?).bind decimalSign?).any (· != 0) then
      warn row.line "GCPL-REST-INTERVAL" s!"EC-Lab {release} saves dt1 (s) as 0 for this rest-only step at Ns {col}"

private def checkEisColumn (native : Option String) (limit : Option DeviceProfile) (t : Technique) (col : Nat) :
    Checks Unit := do
  for key in ["fi", "ff"] do
    let unitKey := "unit " ++ key
    numberCell t key col (positive := true)
    if let some unit ← requiredCell t unitKey col then
      unless ["Hz", "kHz", "MHz", "GHz", "mHz", "µHz", "μHz", "uHz", "nHz"].contains unit do
        report (t.row? unitKey).get!.line "EIS-UNIT" s!"expected a frequency unit for {key} (column {col+1})"
    checkEisCeiling limit t key unitKey col
  unless native.isSome && t.name == peis && t.cell? "Mode" col == some "Single sine" do return
  let some row := t.row? "Va (mV)" | return
  let some value := row.cells[col]? | return
  if !value.isEmpty && (decimalSign? value).isNone then
    warn row.line "PEIS-AMPLITUDE" s!"nonnumeric Va (mV) '{value}' cannot be preserved at Ns {col}"

/-- Column rules by exact technique name. None means only the shared structure is checked. -/
private def columnRule? (name : String) (native : Option String) (limit : Option DeviceProfile) :
    Option (Technique → Nat → Checks Unit) :=
  match name with
  | "Open Circuit Voltage" => some fun t col => duration t "tR (h:m:s)" col
  | "Battery Capacity Determination" => some fun t col => do
    duration t "t1 (h:m:s)" col
    for key in ["EM1 (V)", "EM2 (V)"] do numberCell t key col
    checkBcdDirections t col
  | "Tafel Plot" | "Cyclic Voltammetry" | "Linear Sweep Voltammetry" => some fun t col =>
    quantity t "dE/dt" "dE/dt unit" col (positive := true)
  | "Galvanostatic Cycling with Potential Limitation" => some fun t col => do
    duration t "t1 (h:m:s)" col
    numberCell t "EM (V)" col
    if let some value ← requiredCell t "EL (V)" col then
      if value != "pass" then numberCell t "EL (V)" col
    if let some release := native then checkGcplRestInterval release t col
  | "Chronopotentiometry" => some fun t col => duration t "ts (h:m:s)" col
  | "Chronoamperometry / Chronocoulometry" => some fun t col => duration t "ti (h:m:s)" col
  | "External Application" => some fun t col => discard <| requiredCell t "App Name" col
  | _ => if name == peis || name == geis then some (checkEisColumn native limit) else none

/-- `native`: the release, when its native checks apply. `limit`: the declared device's limits. -/
def checkStandard (t : Technique) (size : Nat) (native : Option String := none)
    (limit : Option DeviceProfile := none) : Checks Unit := do
  let some rule := columnRule? t.name native limit |
    uncovered t.line "COVERAGE-TECHNIQUE" s!"no rules specific to {t.name}; only the shared structure was checked"
  for col in [:size] do rule t col
  let cycleTechniques := ["Galvanostatic Cycling with Potential Limitation",
    "Chronopotentiometry", "Chronoamperometry / Chronocoulometry", peis, geis]
  if cycleTechniques.contains t.name && ((t.row? "goto Ns'").isSome || (t.row? "nc cycles").isSome) then
    -- A single-sequence export can omit the Ns row. Inactive branches retain saved values.
    for col in [:size] do
      if let some count ← natural t "nc cycles" col then
        if count > 0 then
          sequenceTarget t "goto Ns'" col size (allowStop := t.name == "Galvanostatic Cycling with Potential Limitation")

end MpsLint.Rules
