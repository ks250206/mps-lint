import MpsLint.Rules.Fields

namespace MpsLint.Rules

/-- Hardware limits of a device, as EC-Lab 11.50, 11.62.9 and 11.72.4 applied them to a virtual
    instrument of that model on import. EC-Lab replaced each value beyond a limit and kept the settings. -/
structure DeviceProfile where
  name : String
  /-- Highest EIS frequency as digits × 10^exponent Hz, with its label. -/
  eisCeiling : Option (Nat × Int × String) := none
  maxBandwidth : Nat
  /-- I Range choices the device lacks; EC-Lab replaced them with 10 mA. -/
  missingRanges : List String := []

/-- Profiles keyed by the header's `Device :` value and the release that wrote the file. The VMP-300
    capped fi at 7 MHz in 11.50 and 11.62.9 and kept 10 MHz in 11.72.4. -/
def deviceProfile? (device : Option String) (release : Option (Nat × Nat) := none) : Option DeviceProfile :=
  match device with
  | some "VMP3" => some { name := "VMP3", eisCeiling := some (1, 6, "1 MHz"), maxBandwidth := 7,
                          missingRanges := ["100 nA", "10 nA"] }
  | some "VMP-300" =>
    let ceiling := if release == some (11, 50) || release == some (11, 62) then some (7, 6, "7 MHz") else none
    some { name := "VMP-300", eisCeiling := ceiling, maxBandwidth := 9 }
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

/-- Whether a positive frequency exceeds `digits × 10^exponent` Hz, compared exactly; none if unreadable. -/
def frequencyAbove? (value unit : String) (limit : Nat × Int) : Option Bool := do
  let scale ← unitExponent? unit
  let (digits, last) ← decimalDigits? value
  let (mantissa, exponent) := limit
  let ceiling := (toString mantissa).toList
  -- Powers of ten of the leading digits.
  let lead := (digits.length : Int) - 1 + last + scale
  let ceilingLead := (ceiling.length : Int) - 1 + exponent
  if lead != ceilingLead then return lead > ceilingLead
  -- Same power of ten: compare the digits, padded with zeros to the same length.
  let width := max digits.length ceiling.length
  let pad (l : List Char) := l ++ List.replicate (width - l.length) '0'
  return decide (pad ceiling < pad digits)

/-- Warn when an EIS frequency exceeds the device's ceiling. -/
def checkEisCeiling (device : Option DeviceProfile) (t : Technique) (key unitKey : String) (col : Nat) :
    Checks Unit := do
  let some device := device | return
  let some (mantissa, exponent, label) := device.eisCeiling | return
  let some value := t.cell? key col | return
  let some unit := t.cell? unitKey col | return
  if frequencyAbove? value unit (mantissa, exponent) == some true then
    warn (t.row? key).get!.line "EIS-FREQ-MAX"
      s!"{key} {value} {unit} at Ns {col} exceeds the {device.name} upper limit of {label}; EC-Lab sets it to {label}"

/-- I Range names EC-Lab 11.72.4 kept on a VMP-300 channel. It saved `100 µA` as 10 mA ("shunt 12 A is not
    available"), and earlier probes saw 1 nA, 400 mA and 10 A replaced as well. -/
def vmpRanges : List String :=
  ["Auto", "1 A", "100 mA", "10 mA", "1 mA", "100 uA", "10 uA", "1 uA", "100 nA", "10 nA"]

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
      else if row.key == "I Range" && !cell.isEmpty && !vmpRanges.contains cell then
        let ascii := (cell.replace "µ" "u").replace "μ" "u"
        let advice := if vmpRanges.contains ascii then s!"; write '{ascii}'" else ""
        warn row.line "DEVICE-I-RANGE"
          s!"I Range '{cell}' at Ns {col} is not an I Range name of the {device.name}; EC-Lab replaces it{advice}"

end MpsLint.Rules
