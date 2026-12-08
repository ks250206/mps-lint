import MpsLint.Model

namespace MpsLint.Rules

abbrev Checks := StateM (Array Diagnostic)

def report (line : Nat) (code msg : String) : Checks Unit :=
  modify (·.push ⟨line, code, msg, .error⟩)

def warn (line : Nat) (code msg : String) : Checks Unit :=
  modify (·.push ⟨line, code, msg, .warning⟩)

abbrev uncovered := warn

-- Report the sequence even if the offending row (and hence its line) is absent.
def requiredCell (t : Technique) (key : String) (col : Nat) : Checks (Option String) := do
  let row := t.row? key
  let cell := row.bind fun r => r.cells[col]?
  if let some value := cell.filter (!·.isEmpty) then return some value
  report ((row.map (·.line)).getD t.line) "MPS-REQUIRED" s!"missing {key} (column {col+1})"
  return none

def natural (t : Technique) (key : String) (col : Nat) (allowPlus : Bool := false) :
    Checks (Option Nat) := do
  let some s ← requiredCell t key col | return none
  let digits := if allowPlus && s.startsWith "+" then (s.drop 1).toString else s
  if let some n := digits.toNat? then return some n
  report (t.row? key).get!.line "MPS-INTEGER" s!"{key} needs a nonnegative integer (column {col+1})"
  return none

private def unsignedPart (s : String) : String :=
  if s.startsWith "+" || s.startsWith "-" then (s.drop 1).toString else s

-- Validate decimal notation without rounding, underflow, or expanding exponents.
def decimalSign? (s : String) : Option Int := do
  let parts := (unsignedPart s).toLower.splitOn "e"
  let mantissa ← match parts with
    | [m] => some m
    | [m, e] => if (unsignedPart e).toNat?.isSome then some m else none
    | _ => none
  let parts := (mantissa.replace "," ".").splitOn "."
  guard (parts.length ≤ 2)
  let digits := String.join parts
  guard (!digits.isEmpty && digits.toList.all Char.isDigit)
  return if digits.toList.all (· == '0') then 0 else if s.startsWith "-" then -1 else 1

/-- Significant digits after the decimal point of a plain decimal, ignoring trailing zeros: 4 for `0.0785`, 3 for `0.1570`.
    None for other notations. -/
def fractionDigits? (s : String) : Option Nat := do
  guard (decimalSign? s).isSome
  guard (!(s.toLower.contains 'e'))
  match (s.replace "," ".").splitOn "." with
  | [_] => some 0
  | [_, frac] => some (frac.toList.reverse.dropWhile (· == '0')).length
  | _ => none

/-- EC-Lab 11.50 saved MB control, limit and record values and GCPL `Is` with three decimals:
    0.0785 became 0.079 and 3.6125 became 3.612, while 78.5 uA kept its value. -/
def checkThreeDecimals (release : String) (t : Technique) (key : String) (col : Nat) : Checks Unit := do
  let some row := t.row? key | return
  let some value := row.cells[col]? | return
  if (fractionDigits? value).any (· > 3) then
    warn row.line "DECIMALS"
      s!"EC-Lab {release} saves {key} '{value}' at Ns {col} with three decimals and rounds the rest; write it in a smaller unit"

def numberCell (t : Technique) (key : String) (col : Nat)
    (positive : Bool := false) : Checks Unit := do
  if let some value ← requiredCell t key col then
    let sign := decimalSign? value
    if sign.isNone || (positive && sign != some 1) then
      let expected := if positive then "a positive number" else "a number"
      report (t.row? key).get!.line "MPS-QUANTITY" s!"{key} needs {expected} (column {col+1})"

def quantity (t : Technique) (key unit : String) (col : Nat)
    (positive : Bool := false) : Checks Unit := do
  numberCell t key col positive
  discard <| requiredCell t unit col

def isCurrentUnit (s : String) : Bool :=
  ["A", "mA", "µA", "μA", "uA", "nA", "pA", "fA"].contains s

/-- References EC-Lab 11.72.4 kept for a potential. It saved an unknown one (for example `Li`) as Eoc. -/
def potentialReferences : List String := ["Ref", "Eoc", "Ectrl", "Emeas"]

/-- References EC-Lab 11.72.4 kept for a current. It saved an unknown one (for example `Ref`) as <None>. -/
def currentReferences : List String := ["<None>", "Ictrl"]

/-- Warn when a reference cell holds a name EC-Lab replaces. -/
def checkReference (release : String) (line : Nat) (place value : String) (choices : List String) :
    Checks Unit := do
  if value.isEmpty || choices.contains value then return
  if (potentialReferences ++ currentReferences).contains value then
    warn line "VS-REFERENCE"
      s!"'{value}' at {place} is not a reference EC-Lab {release} keeps here ({String.intercalate ", " choices})"
  else
    warn line "VS-REFERENCE"
      s!"EC-Lab {release} does not know reference '{value}' at {place} and replaces it (Eoc for a potential, <None> for a current); use {String.intercalate ", " choices}"

def requiredUnit (t : Technique) (key : String) (col : Nat)
    (code : String) (accept : String → Bool) : Checks Unit := do
  if let some unit ← requiredCell t key col then
    unless accept unit do
      report (t.row? key).get!.line code s!"invalid {key} for Ns {col}"

private def validDuration (s : String) : Bool := Id.run do
  let [hours, minutes, seconds] := s.splitOn ":" | return false
  let parts := (seconds.replace "," ".").splitOn "."
  if parts.length > 2 then return false
  let some whole := parts.head? | return false
  if !parts.all (fun p => !p.isEmpty && p.toList.all Char.isDigit) then return false
  return hours.toNat?.isSome && minutes.toNat?.any (· < 60) && whole.toNat?.any (· < 60)

def duration (t : Technique) (key : String) (col : Nat) : Checks Unit := do
  if let some value ← requiredCell t key col then
    unless validDuration value do
      report (t.row? key).get!.line "MPS-DURATION" s!"invalid {key} duration (column {col+1})"

def durationIsZero? (s : String) : Option Bool := do
  guard (validDuration s)
  return !s.toList.any (fun c => '1' ≤ c && c ≤ '9')

def flag (t : Technique) (key : String) (col : Nat) : Checks (Option Bool) := do
  let some n ← natural t key col | return none
  if n <= 1 then return some (n == 1)
  report (t.row? key).get!.line "MPS-FLAG" s!"{key} must be 0 or 1 (column {col+1})"
  return none

end MpsLint.Rules
