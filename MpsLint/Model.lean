import Std

namespace MpsLint

structure Diagnostic where
  line : Nat
  code : String
  message : String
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

def isModularControl (name : String) : Bool :=
  name == "Modular Galvano" || name == "Modular Potentio"

def hasFixedWidthSequences (name : String) : Bool :=
  name == "Modulo Bat" || isModularControl name

/-- Infer Ns 0 only for a known sequence table with one cell per parameter row. -/
def Technique.sequenceCount? (t : Technique) : Option Nat := do
  if let some ns := t.row? "Ns" then return ns.cells.size
  guard (hasFixedWidthSequences t.name && !t.rows.isEmpty && t.rows.all (·.cells.size == 1))
  return 1

structure Document where
  techniques : Array Technique := #[]
  diagnostics : Array Diagnostic := #[]
  ecLabRelease : Option (Nat × Nat) := none

end MpsLint
