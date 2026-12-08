import MpsLint

namespace MpsLintTests

open MpsLint

-- All examples are constructed here from invented settings.
def field (s : String) : String :=
  s ++ String.ofList (List.replicate (20 - s.utf8ByteSize) ' ')

def row (label : String) (cells : List String) : String :=
  field label ++ String.join (cells.map field)

def syntheticFile (name : String) (rows : List String) : String :=
  String.intercalate "\r\n" (["EC-LAB SETTING FILE", "", "Number of linked techniques : 1",
    "", "Technique : 1", name] ++ rows)

def ecLabVersion (version src : String) : String :=
  src.replace "Technique : 1" s!"EC-LAB for windows v{version} (software)\r\n\r\nTechnique : 1"

def check (ok : Bool) (msg : String) : IO Unit :=
  unless ok do throw (IO.userError msg)

def checkCodes (name : String) (src : String) (codes : List String) : IO Unit := do
  let actual := (lint (parse src.toUTF8)).toList.map (·.code)
  check (actual == codes) s!"{name}: expected {codes}, got {actual}"

def changed (base key : String) (before after : List String) : String :=
  base.replace (row key before) (row key after)

end MpsLintTests
