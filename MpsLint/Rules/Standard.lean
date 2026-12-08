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

/-- Rows EC-Lab 11.50, 11.62.9 and 11.72.4 set to 0 at GCPL Ns 0 ("must be null for Ns = 0"). Ns 0 runs
    only its rest (tR); a rest-only step at a later Ns kept its dt1. -/
private def gcplInitialRestZeros : List String :=
  ["Is", "t1 (h:m:s)", "dE1 (mV)", "dt1 (s)", "EM (V)", "tM (h:m:s)", "Im", "dI/dt", "dq", "dtq (s)",
   "dQM", "dxM"]

private def checkGcplInitialRest (release : String) (t : Technique) : Checks Unit := do
  let nonzero := gcplInitialRestZeros.filter fun key =>
    match t.cell? key 0 with
    | some value => (decimalSign? value).any (· != 0) || durationIsZero? value == some false
    | none => false
  let some first := nonzero.head? | return
  warn (t.row? first).get!.line "GCPL-NS0"
    s!"EC-Lab {release} runs only the rest (tR) at GCPL Ns 0 and sets {String.intercalate ", " nonzero} to 0; start the first current step at Ns 1"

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
    if let some release := native then
      if col == 0 then checkGcplInitialRest release t
      checkThreeDecimals release t "Is" col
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
    let gcpl := t.name == "Galvanostatic Cycling with Potential Limitation"
    for col in [:size] do
      if let some count ← natural t "nc cycles" col then
        if count > 0 then
          sequenceTarget t "goto Ns'" col size (allowStop := gcpl)
          if let some release := native then
            if gcpl && (t.cell? "goto Ns'" col).bind String.toNat? == some 0 then
              warn (t.row? "goto Ns'").get!.line "GCPL-LOOP-TARGET"
                s!"EC-Lab {release} needs goto Ns' of 1 or more and resets goto Ns' and nc cycles at Ns {col}; Ns 0 is the initial rest"

end MpsLint.Rules
