import MpsLint.Rules.Sequences

namespace MpsLint.Rules

private def checkCccvSlots (t : Technique) (col : Nat) (countKey stem : String)
    (limit : Bool) : Checks Unit := do
  let some n ← natural t countKey col | return
  if n > 4 then
    report (t.row? countKey).get!.line "CCCV-SLOTS" s!"{countKey} exceeds four at Ns {col}"
    return
  for i in [1:n+1] do
    let slot := stem ++ toString i
    let ty ← requiredCell t (slot ++ "_Typ") col
    numberCell t (slot ++ "_Val") col
    if ty.any (["Time", "Ewe", "Ece", "I", "Q"].contains ·) then
      discard <| requiredCell t (slot ++ "_Unit") col
    if limit then discard <| requiredCell t (slot ++ "_Comp") col

def checkCccv (t : Technique) (col : Nat) : Checks Unit := do
  for (switch, limits, records, stem) in [
      ("Apply", "App_NbL", "App_Nb_R", "App"),
      ("Hold", "Hold_Nb_L", "Hold_Nb_R", "Hold"),
      ("Rest", "Rest_Nb_L", "Rest_Nb_R", "Rest")] do
    if (← flag t switch col) == some true then
      checkCccvSlots t col limits (stem ++ "_L") true
      checkCccvSlots t col records (stem ++ "_R") false
  checkCccvSlots t col "Glob_Nb_L" "Glob_L" true
  if (← flag t "go back" col) == some true then
    if (← natural t "nc" col).any (· > 0) then
      -- Return to the current or an earlier sequence.
      sequenceTarget t "Ns'" col (col+1)

end MpsLint.Rules
