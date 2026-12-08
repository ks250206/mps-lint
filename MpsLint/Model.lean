import Std

namespace MpsLint

inductive Severity where
  | error
  /-- A coverage gap or a setting that may change when EC-Lab imports the file. -/
  | warning
  deriving Repr, BEq

structure Diagnostic where
  line : Nat
  code : String
  message : String
  severity : Severity := .error
  deriving Repr, BEq

structure Row where
  line : Nat
  key : String
  cells : Array String
  deriving Inhabited

structure Technique where
  line : Nat
  number : Option Nat
  name : String
  rows : Array Row
  deriving Inhabited

def Technique.row? (t : Technique) (key : String) : Option Row :=
  t.rows.find? (·.key == key)

def Technique.cell? (t : Technique) (key : String) (col : Nat) : Option String :=
  (t.row? key).bind (·.cells[col]?)

def isModularControl (name : String) : Bool :=
  name == "Modular Galvano" || name == "Modular Potentio"

def hasFixedWidthSequences (name : String) : Bool :=
  name == "Modulo Bat" || isModularControl name

/-- Infer Ns 0 only for a known sequence table with one cell per parameter row. -/
def Technique.sequenceCount? (t : Technique) : Option Nat := do
  if let some ns := t.row? "Ns" then return ns.cells.size
  guard (hasFixedWidthSequences t.name && !t.rows.isEmpty && t.rows.all (·.cells.size == 1))
  return 1

inductive Software where
  | ecLab
  | btLab
  | unknown
  deriving Repr, BEq

structure Document where
  techniques : Array Technique := #[]
  diagnostics : Array Diagnostic := #[]
  ecLabRelease : Option (Nat × Nat) := none
  software : Software := .ecLab
  /-- The header's `Device :` value, e.g. VMP-300 or VMP3. -/
  device : Option String := none

/-- EC-Lab releases whose saving was checked against native round-trips: 11.50, 11.62.9 and 11.72.4
    kept or corrected the same mutated cells (11.50 in its own row layout). -/
def nativeReleases : List (Nat × Nat) := [(11, 50), (11, 62), (11, 72)]

/-- The release as "11.62" when the native checks of that release apply to the document. -/
def Document.nativeRelease? (doc : Document) : Option String := do
  guard (doc.software == .ecLab)
  let (major, minor) ← doc.ecLabRelease
  guard (nativeReleases.contains (major, minor))
  return s!"{major}.{minor}"

end MpsLint
