# QA attempt ledger (Windows)
Use this helper for the actual isolated Rust test executable discovered by Assert-ExactTestDiscovery.ps1. It never builds, discovers, promotes, or runs the release game itself. QA review and visual/source fidelity gates remain separate.

Before starting, prepare a schema 1 JSON plan in the project. Use the independently verified absolute paths and exact SHA256 seals from candidate binding, source/data manifest creation, and actual test discovery. Do not populate expected hashes by guessing or from a replacement after an attempt.

```json
{
  "schema": 1,
  "runtime": {"path": "<absolute candidate release exe>", "sha256": "<64 hex>"},
  "test": {"path": "<absolute isolated discovered test exe>", "sha256": "<64 hex>"},
  "datasetMap": {"path": "<absolute sealed dataset manifest>", "sha256": "<64 hex>"},
  "sourceMap": {"path": "<absolute sealed source manifest>", "sha256": "<64 hex>"},
  "testList": {"path": "<absolute actual --list output>", "sha256": "<64 hex>"},
  "expectedCount": 500,
  "workingDirectory": "<absolute isolated candidate source>",
  "arguments": "--test-threads=1"
}
```

The list is normal Rust libtest output, one exact name followed by ': test', with no duplicate names. The actual invocation must run the full planned list without ignored/filtered/failed tests and use normal non-quiet output (one line 'test <name> ... ok'). Set required environment variables in the owner before launch. This helper binds the map files themselves and prevents writes/deletion of those files and both binaries while running; independent preflight must verify the underlying manifest entries and environment. No claims are made about a compromised OS, test process that forges its own harness output, GPU/visual checks, or full gameplay parity.

```powershell
& .\tools\qa-preflight\QAAttemptLedger.ps1 -Action Start -RunId q512-full -Plan 'D:\dev\26.4.1 Rust\qa\<plan>.json'
& .\tools\qa-preflight\QAAttemptLedger.ps1 -Action Reconcile -RunId q512-full
```

Use the SAME run ID and default ledger root for one logical QA run, including reconnects. Start registers a new GUID attempt directory only when all prior attempts with that run ID have confirmed terminal status; reconciliation cannot launch a process. Do not use a new ID or alternate ledger root to evade RUNNING/HOLD_UNCERTAIN. The optional LedgerRoot is for isolated test fixtures only. A named mutex serializes registration, then durable owner and child PID/start ticks prevent PID reuse errors. An interrupted registration/launch or missing confirmed exit is HOLD_UNCERTAIN, even if the PID isn't live. Never relaunch blindly or synthesize an exit status. Preserve evidence and investigate independently. A terminal HOLD with confirmed actual exit can be retried in a new GUID without overwriting evidence.

Each attempt contains plan.json, owner.json, launch-intent.json, child.json, stdout.txt, stderr.txt and receipt.json as applicable. Receipt binds plan, artifacts, owner/child/launch record hashes, log hashes, actual exit and completed count. Reconcile rechecks exact artifact hashes, log hashes and the exact set of names; if any binding changes it returns HOLD_UNCERTAIN. Only the actual owner can write a newly completed receipt after waiting for the child exit. Receipt PASS requires actual exit 0, exact count and names, no skipped/failed/filtered tests and matching hashes. Do not interpret script shell exit code 0 alone as QA PASS. Inspect returned status and exact attempt receipt; missing JSON or HOLD is not PASS. Relative paths are not recommended; all paths must resolve under the project without reparse points.

Synthetic proof: run QAAttemptSynthetic.ps1. It invokes only a copied Windows PowerShell executable with a tiny fake-harness script and uses a unique prefixed fixture directory. It verifies two actual HOLD exits (count mismatch exit 0; complete-looking nonzero exit 7), exact complete exit 0 PASS, unique paths, live and stale owner refusal, changed dataset hash invalidation and restored input recognition. These fixtures are not Native tests or evidence for publication.

## Optional per-attempt output paths

Add any of these three optional fields to the same schema 1 plan. Legacy plans without them still work.

```json
{
  "outputEnvs": {
    "XYO_SOURCE_RESULTS": "source/results.json",
    "XYO_SOURCE_INPUT": "input/reference.json",
    "XYO_CAPTURE_DIRECTORY": "captures"
  },
  "preparedDirectories": ["source", "captures"],
  "sealedCopies": [
    {
      "path": "<absolute verified source reference file>",
      "sha256": "<64 hex>",
      "destination": "input/reference.json"
    }
  ]
}
```

All relative paths are rooted at <attempt GUID>/outputs, not the caller cwd or candidate source directory. Only uppercase XYO_* environment names are accepted. Absolute paths, traversal, Windows reserved devices, duplicate output paths, and reparse points are refused. The output root and mapped destinations must not already exist before preparation. Prepared directories are explicit; mapped file parents should be listed if the child does not create them itself. A mapping may point to an explicitly prepared directory or copied input. Sealed copy source and destination are hash-checked and locked read-only for actual execution; do not use a sealed copy for mutable output. The source must remain accessible at reconciliation. Copied files and prepared directories are created only inside the fresh attempt output root.

The owner sets exactly the mapped environment variables just for Start-Process, records the resolved actual absolute environment in launch-intent.json (covered by the receipt hash), and restores its old values including absent variables immediately after starting the child. The child inherits the attempt-specific paths. The copied plan hash includes the mapping, prepared directories and copy declarations. Reconcile validates the mapping and hashes of sealed copies, but does not declare generated output content correct: downstream source/visual QA must inspect and hash real generated outputs against their oracles. Use mappings for every generated file/dir that the existing tests otherwise share across attempts. Do not set a hard-coded stale output environment variable outside the plan.

Synthetic output checks use two actual fake child invocations with identical relative output mappings. Each writes its own absolute path into its own child.txt under the unique attempt GUID and reads a sealed copied input. Both pass exact-count checks; owner environment is restored, traversal is rejected before registration, and the legacy synthetic plans still work.

## Full libtest output with source diagnostics

Use `--nocapture --test-threads=1` (and no quiet/terse format) for tests that emit source markers. The ledger permits a multiline completion only with an explicit single-thread nocapture argument in the sealed plan: exact planned test header, diagnostic rows, then exactly one standalone `ok` before another test header or the final summary. Inline `test <name> ... ok` remains supported. Duplicate/unknown names, explicit non-ok statuses, missing completion, orphan standalone `ok`, multiple running/summary rows, or any count/exit/filter mismatch remain HOLD. Parallel nocapture output is not supported because marker rows can interleave and destroy name-to-result association. Quiet dot-only output cannot establish exact names.

A read-only parser control used actual prior q511 source-survival-v5.stdout.log (SHA256 A1FA0427368A3924B44DC98077942896AD85E8980E49FFE1097565E3BDA3F189), finding all 5 exact names from the sealed discovery list; disabling split support rejected it. The historical targeted run had 472 filtered tests, so it is deliberately not an actual full-run ledger PASS. Synthetic actual children verify multiline exact success, duplicate/missing completion and disabled-split rejection, each with actual exit 0 and a matching-looking final count; only the exact valid case passes.

## Captured grouped output (bounded parallel full suite)

For a concurrency-audited test set, seal `arguments = "--show-output --test-threads=4 --color never"`. This is separate from the serial nocapture mode above. An explicit 1..4 thread count, ordinary captured output, and non-quiet pretty format are required before launch. Do not combine `--nocapture` with grouped output. The parser counts only exact named `test <name> ... ok` harness completion rows before the first successes section. It verifies unique known stdout group headers and their successes-list binding; captured source marker text, even a completion-looking line or standalone `ok`, cannot count as another completed test. Duplicate/unknown/missing actual completion, duplicate/unknown output groups, malformed successes sections, and nonzero exit or count/filter mismatch HOLD. Preserve existing independent exact source-marker and generated-output evidence checks.

A local exact q512 tiny control ran four read-only original water tests with three pinned source fixtures and the local verified 26.4.1 JAR. Serial actual 4/4 (478 filtered, 1095ms wall/1.07s harness), grouped actual 4/4 (478 filtered, 984ms/0.96s), all five source marker rows identical. Test SHA 402E6083C872136CA3951F6DD7915D3E54978DA0EF57AEA52F09230D92E92B99; proof under qa/milestone-512dev-fluid-weather-effects-prestage/QAAttemptParallelTiny-332e4e95378746cfaf278cd360a06eb2, receipt SHA E6DB72826A07FBDF7CDE8F7365EFA508FF88DC8BD066974433389EE10214C1AD. This is NOT a full-suite performance or parity claim, and the original full q512 ledger remains serial. Synthetic actual children verify grouped success and five failure cases with matching-looking counts and real exit 0; invalid five-thread grouping is refused before registration.

For q513 keep the full exact discovered plan and all 22 inherited output mappings, prepared ground output directory and two immutable pack copies. Source read-only audit found one apparent shared temp prefix in forest_flower.rs, but its ranges 0..4 and 4..12 produce disjoint files; no confirmed collision or production-source change. Shared ground output directory contains distinct generated save/TSV paths and immutable fixture ZIP inputs. A static audit is not full parallel execution proof; if actual full parallel run fails, preserve its unique attempt and investigate exact failures, never change assertions or promote. A retry remains subject to the actual terminal-exit/receipt rules.
