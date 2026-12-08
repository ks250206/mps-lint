import MpsLintTests.Coverage
import MpsLintTests.Dataset
import MpsLintTests.ModularControl
import MpsLintTests.ModuloBat
import MpsLintTests.Native1162
import MpsLintTests.Parser
import MpsLintTests.Standard

open MpsLintTests

def main : IO Unit := do
  checkParser
  checkModular
  checkModuloBat
  checkNonMb
  checkCoverage
  checkDataset
  checkNative1162
  IO.println "Passed MPS parser and lint regression checks."
