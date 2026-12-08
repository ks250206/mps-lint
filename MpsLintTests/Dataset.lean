import MpsLintTests.Support

namespace MpsLintTests

open MpsLint

private def readFixture (stem : String) : IO Document := do
  let path := System.FilePath.mk "dataset" / "vmp300" / (stem ++ ".mps")
  let doc := parse (← IO.FS.readBinFile path)
  let diagnostics := lint doc
  check diagnostics.isEmpty s!"{path}: {repr diagnostics}"
  return doc

def checkDataset : IO Unit := do
  let singles := #["ocv", "ca", "cp", "cv", "lsv", "peis", "geis", "bcd", "gcpl", "mg", "mp", "mb"]
  let linked ← readFixture "linked"
  check (linked.techniques.size == singles.size + 1) "linked fixture: expected 13 techniques"
  for (stem, index) in singles.zipIdx do
    let doc ← readFixture stem
    check (doc.techniques.size == 1) s!"{stem}: expected one technique"
    let one := doc.techniques[0]!
    let part := linked.techniques[index]!
    let params := fun (t : Technique) => t.rows.map fun r => (r.key, r.cells)
    check (one.name == part.name && params one == params part)
      s!"{stem}: standalone settings differ from linked technique {index + 1}"
  let loop := linked.techniques.back!
  check (linked.techniques[11]!.name == "Modulo Bat" && loop.name == "Loop" &&
    (loop.row? "goto Ne").map (·.cells) == some #["12"] &&
    (loop.row? "nt times").map (·.cells) == some #["1"])
    "linked fixture: expected Loop to return to MB once"

end MpsLintTests
