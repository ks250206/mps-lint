import MpsLint.Rules.Fields

namespace MpsLint.Rules

private def checkRowOrder (t : Technique) (start : Nat) (keys : List String)
    (code release : String) : Checks Unit := do
  for (expected, offset) in keys.zipIdx do
    let row := t.rows[start + offset]?
    if row.map (·.key) != some expected then
      report ((row.map (·.line)).getD t.rows[start]!.line) code
        s!"EC-Lab {release} expects {expected} at this position in {t.name}"
      return

/-- Check rows whose position differs across the two known EC-Lab file layouts.
    Exporters may save unused slots; those slots occupy positions as well. -/
def checkEcLabLayout (t : Technique) (version : Option (Nat × Nat)) : Checks Unit := do
  let some (11, minor) := version | return
  unless minor == 50 || minor == 62 do return
  let release := s!"11.{minor}"
  if t.name == "Galvanostatic Cycling with Potential Limitation" then
    let some start := t.rows.findIdx? (·.key == "dxM") |
      report t.line "GCPL-LAYOUT" s!"EC-Lab {release} expects dxM before delta SoC (%)"
    checkRowOrder t start ["dxM", "delta SoC (%)", "tR (h:m:s)"] "GCPL-LAYOUT" release
  if t.name == "Modulo Bat" then
    let some start := t.rows.findIdx? (·.key == "lim_nb") | return
    let extra := if minor == 62 then ["Qprev_pct"] else []
    let mut keys := ["lim_nb"]
    for kind in ["lim", "rec"] do
      if kind == "rec" then keys := keys ++ ["rec_nb"]
      let fields := if kind == "lim" then
        ["type", "comp"] ++ extra ++ ["Q", "value", "value_unit", "action", "seq"]
        else ["type", "value", "value_unit"]
      for n in [1:4] do
        let stem := kind ++ toString n ++ "_"
        if (t.row? (stem ++ "type")).isSome then
          keys := keys ++ fields.map (stem ++ ·)
    checkRowOrder t start keys "MB-LAYOUT" release

end MpsLint.Rules
