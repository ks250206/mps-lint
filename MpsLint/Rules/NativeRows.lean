import MpsLint.Rules.Fields

namespace MpsLint.Rules

/-- Row labels, in order and after an optional leading `Ns` row, of techniques whose exports in
    dataset/vmp300 EC-Lab 11.50, 11.62.9 and 11.72.4 re-saved with the same rows. EC-Lab 11.72.4 read
    these rows by label: a Cyclic Voltammetry file with `Reverse scan` for `Reverse Scan` loaded with the
    note "cannot read all parameters" and saved Reverse Scan as 0. Modulo Bat saves a variable number of
    limit and record slots and is checked by its own rules. -/
def nativeRows? : String → Option (List String)
  | "Open Circuit Voltage" => some ["tR (h:m:s)", "dER/dt (mV/h)", "record", "dER (mV)", "dtR (s)",
      "E range min (V)", "E range max (V)"]
  | "Chronoamperometry / Chronocoulometry" => some ["Ei (V)", "vs.", "ti (h:m:s)", "Imax", "unit Imax",
      "Imin", "unit Imin", "dQM", "unit dQM", "record", "dI", "unit dI", "dQ", "unit dQ", "dt (s)",
      "dta (s)", "E range min (V)", "E range max (V)", "I Range", "I Range min", "I Range max",
      "I Range init", "Bandwidth", "goto Ns'", "nc cycles"]
  | "Chronopotentiometry" => some ["Is", "unit Is", "vs.", "ts (h:m:s)", "EM (V)", "dQM", "unit dQM",
      "record", "dEs (mV)", "dts (s)", "E range min (V)", "E range max (V)", "I Range", "Bandwidth",
      "goto Ns'", "nc cycles"]
  | "Cyclic Voltammetry" => some ["Ei (V)", "vs.", "dE/dt", "dE/dt unit", "E1 (V)", "vs.",
      "Step percent", "N", "E range min (V)", "E range max (V)", "I Range", "I Range min",
      "I Range max", "I Range init", "Bandwidth", "E2 (V)", "vs.", "nc cycles", "Reverse Scan",
      "Ef (V)", "vs."]
  | "Linear Sweep Voltammetry" => some ["tR (h:m:s)", "dER/dt (mV/h)", "dER (mV)", "dtR (s)", "dE/dt",
      "dE/dt unit", "Ei (V)", "vs.", "EL (V)", "vs.", "record", "dI", "unit dI", "tI (s)",
      "step percent", "N", "E range min (V)", "E range max (V)", "I Range", "I Range min",
      "I Range max", "I Range init", "Bandwidth"]
  | "Potentio Electrochemical Impedance Spectroscopy" => some ["Mode", "E (V)", "vs.", "tE (h:m:s)",
      "record", "dI", "unit dI", "dt (s)", "fi", "unit fi", "ff", "unit ff", "Nd", "Points", "spacing",
      "Va (mV)", "pw", "Na", "corr", "E range min (V)", "E range max (V)", "I Range", "Bandwidth",
      "nc cycles", "goto Ns'", "nr cycles", "inc. cycle"]
  | "Galvano Electrochemical Impedance Spectroscopy" => some ["Mode", "Is", "unit Is", "vs.",
      "tIs (h:m:s)", "record", "dE (mV)", "dt (s)", "fi", "unit fi", "ff", "unit ff", "Nd", "Points",
      "spacing", "Ia/Va", "Ia", "unit  Ia", "va pourcent", "pw", "Na", "corr", "E range min (V)",
      "E range max (V)", "I Range", "Bandwidth", "nc cycles", "goto Ns'", "nr cycles", "inc. cycle"]
  | "Battery Capacity Determination" => some ["Set I/C", "Is1", "unit Is1", "N1", "I1 sign",
      "t1 (h:m:s)", "EM1 (V)", "EM1 vs.", "EM2 (V)", "EM2 vs.", "dE1 (mV)", "dt1 (s)",
      "Hold NONE/EM1/EM2", "tM (h:m:s)", "Set I limit", "Im", "unit Im", "Nl", "I Range", "Bandwidth",
      "E range min (V)", "E range max (V)", "tR (h:m:s)", "dER/dt (mV/h)", "dER (mV)", "dtR (s)",
      "Charge/Discharge", "Set I/C", "Is2", "unit Is2", "N2", "I2 sign", "t2 (h:m:s)", "Return Ei",
      "use C"]
  | "Galvanostatic Cycling with Potential Limitation" => some ["Set I/C", "Is", "unit Is", "vs.", "N",
      "I sign", "t1 (h:m:s)", "I Range", "Bandwidth", "dE1 (mV)", "dt1 (s)", "EM (V)", "tM (h:m:s)",
      "Im", "unit Im", "dI/dt", "dunit dI/dt", "E range min (V)", "E range max (V)", "dq", "unit dq",
      "dtq (s)", "dQM", "unit dQM", "dxM", "delta SoC (%)", "tR (h:m:s)", "dER/dt (mV/h)", "dER (mV)",
      "dtR (s)", "EL (V)", "goto Ns'", "nc cycles"]
  | "Loop" => some ["goto Ne", "nt times"]
  | _ => none

/-- The impedance layouts above are those of Single sine mode. -/
private def eisTechniques : List String :=
  ["Potentio Electrochemical Impedance Spectroscopy", "Galvano Electrochemical Impedance Spectroscopy"]

/-- Compare a technique's row labels with the native layout of `release` and report the first
    difference. A row EC-Lab does not read leaves the dialog default in place. -/
def checkNativeRows (t : Technique) (release : String) : Checks Unit := do
  let some expected := nativeRows? t.name | return
  if eisTechniques.contains t.name && t.cell? "Mode" 0 != some "Single sine" then return
  let rows := if t.rows[0]?.map (·.key) == some "Ns" then t.rows.toList.drop 1 else t.rows.toList
  let keys := rows.map (·.key)
  if keys == expected then return
  let width := max keys.length expected.length
  let some i := (List.range width).find? (fun i => keys[i]? != expected[i]?) | return
  let line := (rows[i]?.map (·.line)).getD ((rows.getLast?.map (·.line)).getD t.line)
  let message := match expected[i]?, keys[i]? with
    | some want, some got =>
      s!"EC-Lab {release} reads {t.name} rows by label and expects '{want}' here, not '{got}'; a row it does not read keeps its default"
    | some want, none =>
      s!"EC-Lab {release} expects '{want}' and the rows after it at the end of {t.name}; missing rows keep their defaults"
    | none, some got => s!"EC-Lab {release} saves no '{got}' row at the end of {t.name} and does not read it"
    | none, none => ""
  warn line "NATIVE-ROWS" message

/-- Every `vs.` row of a technique names a potential or current reference. EC-Lab 11.72.4 saved a
    PEIS `vs.` of `Li` as Eoc, and EC-Lab 11.50, 11.62.9 and 11.72.4 saved a blank Cyclic Voltammetry `vs.` as Eoc. -/
def checkTechniqueReferences (t : Technique) (release : String) : Checks Unit := do
  for row in t.rows do
    unless row.key == "vs." || row.key.endsWith " vs." do continue
    for h : col in [:row.cells.size] do
      let place := s!"{t.name} '{row.key}' (column {col + 1})"
      let value := row.cells[col]
      if value.isEmpty then
        warn row.line "VS-REFERENCE"
          s!"EC-Lab {release} fills the blank reference at {place} with a default such as Eoc; write Ref or Eoc for a potential, <None> for a current"
      else checkReference release row.line place value (potentialReferences ++ currentReferences)

end MpsLint.Rules
