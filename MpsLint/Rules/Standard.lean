import MpsLint.Rules.Sequences

namespace MpsLint.Rules

private def peis := "Potentio Electrochemical Impedance Spectroscopy"
private def geis := "Galvano Electrochemical Impedance Spectroscopy"

private def checkColumn (t : Technique) (col : Nat) : Checks Unit := do
  match t.name with
  | "Open Circuit Voltage" => duration t "tR (h:m:s)" col
  | "Battery Capacity Determination" =>
    duration t "t1 (h:m:s)" col
    for key in ["EM1 (V)", "EM2 (V)"] do numberCell t key col
  | "Tafel Plot" | "Cyclic Voltammetry" | "Linear Sweep Voltammetry" =>
    quantity t "dE/dt" "dE/dt unit" col (positive := true)
  | "Galvanostatic Cycling with Potential Limitation" => duration t "t1 (h:m:s)" col
  | "Chronopotentiometry" => duration t "ts (h:m:s)" col
  | "Chronoamperometry / Chronocoulometry" => duration t "ti (h:m:s)" col
  | "External Application" =>
    discard <| requiredCell t "App Name" col
  | _ =>
    if t.name == peis || t.name == geis then
      for key in ["fi", "ff"] do
        let unitKey := "unit " ++ key
        numberCell t key col (positive := true)
        if let some unit ← requiredCell t unitKey col then
          unless ["Hz", "kHz", "MHz", "GHz", "mHz", "µHz", "μHz", "uHz", "nHz"].contains unit do
            report (t.row? unitKey).get!.line "EIS-UNIT" s!"expected a frequency unit for {key} (column {col+1})"

def checkStandard (t : Technique) (size : Nat) : Checks Unit := do
  for col in [:size] do checkColumn t col
  let cycleTechniques := ["Galvanostatic Cycling with Potential Limitation",
    "Chronopotentiometry", "Chronoamperometry / Chronocoulometry", peis, geis]
  if cycleTechniques.contains t.name && ((t.row? "goto Ns'").isSome || (t.row? "nc cycles").isSome) then
    -- A single-sequence export can omit the Ns row. Inactive branches retain saved values.
    for col in [:size] do
      if let some count ← natural t "nc cycles" col then
        if count > 0 then
          sequenceTarget t "goto Ns'" col size (allowStop := t.name == "Galvanostatic Cycling with Potential Limitation")

end MpsLint.Rules
