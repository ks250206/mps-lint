import MpsLint

open MpsLint

private def usage := "Usage: mps-lint [--summary] [--strict] [--assume-ec-lab=11.50|11.62|11.72] [--] FILE.mps ..."

private def summary (path : String) (doc : Document) : IO Unit := do
  for t in doc.techniques do
    let n := t.number.map toString |>.getD "?"
    let size := t.sequenceCount?
    let detail := size.map (fun s => if s == 1 then ", 1 sequence" else s!", {s} sequences") |>.getD ""
    IO.println s!"{path}:{t.line}: technique {n}: {t.name}{detail}"
    if t.name == "Modulo Bat" then
      if let some modes := t.row? "ctrl_type" then
        for i in [:modes.cells.size] do
          IO.println s!"  Ns {i}: {modes.cells[i]!}"

def main (args : List String) : IO UInt32 := do
  let mut files := #[]
  let mut showSummary := false
  let mut strict := false
  let mut assumeEcLabRelease := none
  let mut options := true
  for arg in args do
    if options && arg == "--" then options := false
    else if options && arg == "--summary" then showSummary := true
    else if options && arg == "--strict" then strict := true
    else if options && arg == "--assume-ec-lab=11.50" then assumeEcLabRelease := some (11, 50)
    else if options && arg == "--assume-ec-lab=11.62" then assumeEcLabRelease := some (11, 62)
    else if options && arg == "--assume-ec-lab=11.72" then assumeEcLabRelease := some (11, 72)
    else if options && (arg == "--help" || arg == "-h") then IO.println usage; return 0
    else if options && arg.startsWith "-" then IO.eprintln usage; return 2
    else files := files.push arg
  if files.isEmpty then IO.eprintln usage; return 2
  let mut status : UInt32 := 0
  for path in files do
    try
      let doc := parse (← IO.FS.readBinFile path) assumeEcLabRelease
      if showSummary then summary path doc
      let ds := lint doc
      for d in ds do
        let tag := if d.severity == .warning then "warning: " else ""
        IO.eprintln s!"{path}:{d.line}: {tag}{d.code}: {d.message}"
      if ds.any (fun d => strict || d.severity == .error) then status := max status 1
    catch e =>
      IO.eprintln s!"{path}: {e}"
      status := 2
  return status
