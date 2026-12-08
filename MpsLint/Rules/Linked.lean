import MpsLint.Rules.Fields

namespace MpsLint.Rules

/-- `allowPlus`: natively checked releases keep a "+12" target. -/
def checkLoop (t : Technique) (previous : Array Nat) (allowPlus : Bool := false) : Checks Unit := do
  let dest ← natural t "goto Ne" 0 (allowPlus := allowPlus)
  if let some n := dest then
    if !previous.contains n then
      report (t.row? "goto Ne").get!.line "MPS-TECH-TARGET" "goto Ne must identify an earlier technique"
  discard <| natural t "nt times" 0

def checkWait (t : Technique) (col : Nat) (previous : Array Nat) : Checks Unit := do
  if (← natural t "select" col) == some 1 then
    duration t "td (h:m:s)" col
    if (← flag t "from" col) == some true then
      if let some n ← natural t "tech. num." col then
        unless previous.contains n do
          report (t.row? "tech. num.").get!.line "MPS-TECH-TARGET" "Wait must reference an earlier technique"

end MpsLint.Rules
