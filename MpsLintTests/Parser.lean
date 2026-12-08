import MpsLintTests.Support

namespace MpsLintTests

open MpsLint

def checkParser : IO Unit := do
  let sample := syntheticFile "Synthetic" [row "Ns" ["0"]]
  checkCodes "flexible newline and byte order mark" ("\uFEFF" ++ sample.replace "\r\n" "\n") []
  checkCodes "header count" (sample.replace "techniques : 1" "techniques : 3") ["MPS-COUNT"]
  checkCodes "technique identifier" (sample.replace "Technique : 1" "Technique : x") ["MPS-NUMBER"]
  checkCodes "missing name before table" (sample.replace "Synthetic\r\n" "") ["MPS-NAME"]
  checkCodes "file signature" (sample.replace "EC-LAB SETTING FILE" "other") ["MPS-HEADER"]
  let raw := (syntheticFile "Synthetic" [row "Ns" ["0","1"]] ++ "\n" ++ field "unit").toUTF8
  let bytes := raw ++ ByteArray.mk #[181] ++ ("A" ++ String.ofList (List.replicate 18 ' ') ++ "mA").toUTF8
  let legacy := parse bytes
  check (legacy.techniques[0]!.rows[1]!.cells == #["µA","mA"] && (codesOf .error legacy).isEmpty) "legacy byte alignment"
  let desc := "synthetic text longer than a single fixed-width table cell"
  let doc := parse (syntheticFile "External Application" [field "Parameters" ++ desc]).toUTF8
  check (doc.techniques[0]!.rows[0]!.cells == #[desc]) "long scalar text"
  checkCodes "repeated ordinary labels" (syntheticFile "Synthetic" [row "vs." ["Ref"], row "vs." ["Eoc"]]) []
  let withDevice := sample.replace "Technique : 1" "Device : VMP3\r\n\r\nTechnique : 1"
  check ((parse withDevice.toUTF8).device == some "VMP3") "header device"
  check ((parse sample.toUTF8).device == none) "no header device"
  let deviceRow := syntheticFile "Synthetic" [row "Ns" ["0"], "Device : VMP3"]
  check ((parse deviceRow.toUTF8).device == none) "device text inside a technique"

end MpsLintTests
