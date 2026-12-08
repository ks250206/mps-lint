import MpsLint.Model

namespace MpsLint

private def decode (b : ByteArray) : String :=
  (String.fromUTF8? b).getD (String.ofList (b.data.toList.map (fun x => Char.ofNat x.toNat)))

private def trim (s : String) := s.trimAscii.toString

-- Split before decoding. A non-ASCII byte in one cell must never move the next cell.
private def linesOf (b : ByteArray) : Array ByteArray := Id.run do
  let mut start := if b.extract 0 3 == ByteArray.mk #[239,187,191] then 3 else 0
  let mut lines := #[]
  for i in [start:b.size] do
    if b[i]! == 10 then
      let stop := if i > start && b[i-1]! == 13 then i-1 else i
      lines := lines.push (b.extract start stop)
      start := i+1
  if start < b.size then lines := lines.push (b.extract start b.size)
  return lines

private def directive? (label s : String) : Option String := do
  let suffix ← s.dropPrefix? label
  let arg ← suffix.trimAscii.dropPrefix? ":"
  return arg.trimAscii.toString

private structure Block where
  line : Nat
  number : Option Nat
  name : String := ""
  body : Array (Nat × ByteArray) := #[]

private def fieldWidth := 20

private def softwareRelease? (s : String) : Option (Nat × Nat) := do
  let suffix ← s.dropPrefix? "EC-LAB for windows v"
  let version ← suffix.dropSuffix? " (software)"
  let major :: minor :: patch := version.toString.splitOn "." | none
  guard (patch.all (fun part => part.toNat?.isSome))
  return (← major.toNat?, ← minor.toNat?)

private def rowKey (raw : ByteArray) := trim (decode (raw.extract 0 fieldWidth))

private def finishBlock (doc : Document) (b : Block) : Document := Id.run do
  let mut ds := doc.diagnostics
  if b.name.isEmpty then ds := ds.push ⟨b.line, "MPS-NAME", "missing technique name", .error⟩
  let explicitNs := b.body.any fun (_, raw) => rowKey raw == "Ns"
  let table := hasFixedWidthSequences b.name || explicitNs
  let mut rows := #[]
  for (line, raw) in b.body do
    let key := rowKey raw
    if key.isEmpty then ds := ds.push ⟨line, "MPS-KEY", "empty parameter label", .error⟩
    let mut cells := #[]
    if table then
      -- With one implicit sequence an unpadded, empty value is still a cell.
      if !explicitNs && raw.size <= fieldWidth then cells := #[""]
      for j in [fieldWidth:raw.size:fieldWidth] do
        cells := cells.push (trim (decode (raw.extract j (j+fieldWidth))))
    else
      -- A scalar text field (e.g. External Application) may exceed 20 bytes.
      cells := #[trim (decode (raw.extract fieldWidth raw.size))]
    rows := rows.push ⟨line, key, cells⟩
  return { doc with techniques := doc.techniques.push ⟨b.line, b.number, b.name, rows⟩, diagnostics := ds }

def parse (bytes : ByteArray) (assumeEcLabRelease : Option (Nat × Nat) := none) : Document := Id.run do
  let lines := linesOf bytes
  let header := lines[0]?.map decode
  let isEcLab := header == some "EC-LAB SETTING FILE"
  let software : Software := if isEcLab then .ecLab
    else if header == some "BT-LAB SETTING FILE" then .btLab else .unknown
  let mut doc : Document := { software, ecLabRelease := if isEcLab then assumeEcLabRelease else none }
  if software == .unknown then
    doc := { doc with diagnostics := #[⟨1, "MPS-HEADER", "expected EC-LAB SETTING FILE or BT-LAB SETTING FILE", .error⟩] }
  let mut decl : Option (Nat × Option Nat) := none
  let mut block : Option Block := none
  for i in [1:lines.size] do
    let raw := lines[i]!
    let line := i+1
    let s := trim (decode raw)
    if s.isEmpty then continue
    if let some arg := directive? "Technique" s then
      if let some prev := block then doc := finishBlock doc prev
      block := some { line, number := arg.toNat? }
      if arg.toNat? != some (doc.techniques.size+1) then
        doc := { doc with diagnostics := doc.diagnostics.push ⟨line, "MPS-NUMBER", s!"expected technique number {doc.techniques.size+1}", .error⟩ }
    else if let some curr := block then
      -- A padded parameter row can be the first thing after a damaged header.
      -- Keep it as a row so that the absent name is diagnosed at the header.
      let paddedField := raw.size > fieldWidth && raw[fieldWidth-2]? == some 32 &&
        raw[fieldWidth-1]? == some 32 && !(trim (decode (raw.extract fieldWidth raw.size))).isEmpty
      if curr.name.isEmpty && curr.body.isEmpty && !paddedField then
        block := some { curr with name := s }
      else
        block := some { curr with body := curr.body.push (line, raw) }
    else if let some arg := directive? "Number of linked techniques" s then
      if decl.isSome then
        doc := { doc with diagnostics := doc.diagnostics.push ⟨line, "MPS-COUNT", "duplicate technique count", .error⟩ }
      else decl := some (line, arg.toNat?)
    else if let some device := directive? "Device" s then
      doc := { doc with device := some device }
    else if isEcLab then
      if let some version := softwareRelease? s then
        doc := { doc with ecLabRelease := some version }
  if let some last := block then doc := finishBlock doc last
  if doc.techniques.isEmpty then
    doc := { doc with diagnostics := doc.diagnostics.push ⟨1, "MPS-NONE", "no technique blocks found", .error⟩ }
  match decl with
  | none => doc := { doc with diagnostics := doc.diagnostics.push ⟨1, "MPS-COUNT", "missing technique count", .error⟩ }
  | some (line, count) =>
    if count != some doc.techniques.size then
      doc := { doc with diagnostics := doc.diagnostics.push ⟨line, "MPS-COUNT", s!"expected a declared count of {doc.techniques.size}", .error⟩ }
  return doc

end MpsLint
