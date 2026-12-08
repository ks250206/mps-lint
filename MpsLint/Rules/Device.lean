import MpsLint.Rules.Fields

namespace MpsLint.Rules

/-- Hardware limits of a device, as EC-Lab 11.72.4 applied them to a virtual instrument of that
    model on import. EC-Lab replaced each value beyond a limit and kept the settings. -/
structure DeviceProfile where
  name : String
  /-- Highest EIS frequency as a power of ten in Hz, with its label. -/
  eisCeiling : Option (Int × String) := none
  maxBandwidth : Nat
  /-- I Range choices the device lacks; EC-Lab replaced them with 10 mA. -/
  missingRanges : List String := []

/-- Profiles keyed by the header's `Device :` value. The VMP-300 kept fi = 10 MHz. -/
def deviceProfile? (device : Option String) : Option DeviceProfile :=
  match device with
  | some "VMP3" => some { name := "VMP3", eisCeiling := some (6, "1 MHz"), maxBandwidth := 7,
                          missingRanges := ["100 nA", "10 nA"] }
  | some "VMP-300" => some { name := "VMP-300", maxBandwidth := 9 }
  | _ => none

private def unitExponent? : String → Option Int
  | "GHz" => some 9
  | "MHz" => some 6
  | "kHz" => some 3
  | "Hz" => some 0
  | "mHz" => some (-3)
  | "µHz" | "μHz" | "uHz" => some (-6)
  | "nHz" => some (-9)
  | _ => none

/-- Significant digits of a positive decimal and the power of ten of its last digit. -/
private def decimalDigits? (s : String) : Option (List Char × Int) := do
  guard (decimalSign? s == some 1)
  let body := (if s.startsWith "+" then (s.drop 1).toString else s).toLower
  let (mantissa, exponent) ← match body.splitOn "e" with
    | [m] => some (m, (0 : Int))
    | [m, e] => do
      let negative := e.startsWith "-"
      let n ← (if negative || e.startsWith "+" then (e.drop 1).toString else e).toNat?
      some (m, if negative then -(n : Int) else n)
    | _ => none
  let parts := (mantissa.replace "," ".").splitOn "."
  let fraction := (parts[1]?).getD ""
  return ((String.join parts).toList.dropWhile (· == '0'), exponent - fraction.length)

/-- Whether a positive frequency exceeds 10^limit Hz, compared exactly; none if unreadable. -/
def frequencyAbove? (value unit : String) (limit : Int) : Option Bool := do
  let scale ← unitExponent? unit
  let (digits, last) ← decimalDigits? value
  let lead := (digits.length : Int) - 1 + last + scale  -- power of ten of the leading digit
  if lead != limit then return lead > limit
  -- Same power of ten: only 1 followed by zeros equals the limit.
  return digits.head? != some '1' || (digits.drop 1).any (· != '0')

/-- Warn when an EIS frequency exceeds the device's ceiling. -/
def checkEisCeiling (device : Option DeviceProfile) (t : Technique) (key unitKey : String) (col : Nat) :
    Checks Unit := do
  let some device := device | return
  let some (exponent, label) := device.eisCeiling | return
  let some value := t.cell? key col | return
  let some unit := t.cell? unitKey col | return
  if frequencyAbove? value unit exponent == some true then
    warn (t.row? key).get!.line "EIS-FREQ-MAX"
      s!"{key} {value} {unit} at Ns {col} exceeds the {device.name} upper limit of {label}; EC-Lab sets it to {label}"

/-- Bandwidth and I Range rows of any technique, against the device's choices. -/
def checkDeviceRows (device : Option DeviceProfile) (t : Technique) : Checks Unit := do
  let some device := device | return
  for row in t.rows do
    for (cell, col) in row.cells.toList.zipIdx do
      if row.key == "Bandwidth" then
        if let some n := cell.toNat? then
          if n > device.maxBandwidth then
            warn row.line "DEVICE-BANDWIDTH"
              s!"Bandwidth {n} at Ns {col} exceeds the {device.name} maximum; EC-Lab sets it to {device.maxBandwidth}"
      if row.key == "I Range" && device.missingRanges.contains cell then
        warn row.line "DEVICE-I-RANGE"
          s!"I Range {cell} at Ns {col} is not available on the {device.name}; EC-Lab sets it to 10 mA"

end MpsLint.Rules
