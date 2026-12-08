import MpsLint.Rules.Fields

namespace MpsLint.Rules

private def gcpl := "Galvanostatic Cycling with Potential Limitation"

private def checkRowOrder (t : Technique) (start : Nat) (keys : List String)
    (code release : String) : Checks Unit := do
  for (expected, offset) in keys.zipIdx do
    let row := t.rows[start + offset]?
    if row.map (·.key) != some expected then
      report ((row.map (·.line)).getD t.rows[start]!.line) code
        s!"EC-Lab {release} expects {expected} at this position in {t.name}"
      return

/-- Exporters may save unused slots; those slots occupy positions as well. -/
private def checkKnownLayout (t : Technique) (minor : Nat) : Checks Unit := do
  let release := s!"11.{minor}"
  if t.name == gcpl then
    let some start := t.rows.findIdx? (·.key == "dxM") |
      report t.line "GCPL-LAYOUT" s!"EC-Lab {release} expects dxM before delta SoC (%)"
    checkRowOrder t start ["dxM", "delta SoC (%)", "tR (h:m:s)"] "GCPL-LAYOUT" release
  if t.name == "Modulo Bat" then
    let some start := t.rows.findIdx? (·.key == "lim_nb") | return
    let extra := if minor ≥ 62 then ["Qprev_pct"] else []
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

/-- Releases with a known row layout; 11.62 and 11.72 save the same rows. -/
def layoutReleases : List (Nat × Nat) := [(11, 50), (11, 62), (11, 72)]

/-- Check rows whose position differs across the known EC-Lab file layouts,
    and say so when the file's software or release has no known layout. -/
def checkEcLabLayout (t : Technique) (version : Option (Nat × Nat)) (software : Software := .ecLab) :
    Checks Unit := do
  unless t.name == gcpl || t.name == "Modulo Bat" do return
  let skip (reason : String) :=
    uncovered t.line "COVERAGE-LAYOUT" s!"row order of {t.name} is not checked {reason}"
  match software, version with
  | .unknown, _ => pure ()  -- The header itself is reported.
  | .btLab, _ => skip "in BT-Lab files"
  | .ecLab, none => skip "without an EC-Lab version; pass --assume-ec-lab=11.50, 11.62 or 11.72"
  | .ecLab, some (major, minor) =>
    if layoutReleases.contains (major, minor) then checkKnownLayout t minor
    else skip s!"for EC-Lab {major}.{minor}; supported releases are 11.50, 11.62 and 11.72"

end MpsLint.Rules
