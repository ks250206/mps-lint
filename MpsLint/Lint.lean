import MpsLint.Parser
import MpsLint.Rules.Cccv
import MpsLint.Rules.Device
import MpsLint.Rules.EcLabLayout
import MpsLint.Rules.Linked
import MpsLint.Rules.ModularControl
import MpsLint.Rules.ModuloBat
import MpsLint.Rules.NativeRows
import MpsLint.Rules.Standard

namespace MpsLint

open Rules

private def checkTechnique (t : Technique) (previous : Array Nat) (doc : Document) : Checks Unit := do
  checkSequenceTable t
  checkEcLabLayout t doc.ecLabRelease doc.software
  let native := doc.nativeRelease?
  if let some release := native then
    checkNativeRows t release
    checkTechniqueReferences t release
  let limit := deviceProfile? doc.device doc.ecLabRelease
  checkDeviceRows limit t
  let size := t.sequenceCount?.getD 1
  match t.name with
  | "Loop" => checkLoop t previous native.isSome
  | "Wait" => for col in [:size] do checkWait t col previous
  | "CCCV cycling" => for col in [:size] do checkCccv t col
  | "Modulo Bat" => checkModuloBat t native limit
  | name =>
    if isModularControl name then checkModularControl t
    else checkStandard t size native limit

def lint (doc : Document) : Array Diagnostic := Id.run do
  let mut result := doc.diagnostics
  let mut previous := #[]
  for t in doc.techniques do
    result := ((checkTechnique t previous doc).run result).2
    if let some n := t.number then previous := previous.push n
  return result

end MpsLint
