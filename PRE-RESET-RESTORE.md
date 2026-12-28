# Pre-reset Minecraft Rust Native recovery

This branch is a source/tool backup, **not** a release, and contains no accepted
20.2 promotion or runnable prebuilt game. Keep the verified 26.4.1 branch and
main separate. The verified release at backup time is 20.1 (commit
e0a7bec43c4c77b9781c3dd1cf8d8c850a442adf). The exact in-progress 20.2 source
snapshot is backup/pre-reset-2026-12-28-20.2 at
e26d066995e03444714e46bf3cc0142286896abb.

## What is backed up

- The 153 exact in-progress Rust/Cargo source files, plus the same four
  public project documents/config files as the verified source branch.
- Audited project-owned PowerShell/Python/C++ QA/build/recovery helpers,
  original-source Java test harnesses (not the upstream game source or
  resource files), and selected non-secret configuration/fixture hash manifests.
- Helper file paths, sizes and SHA-256 values in PRE-RESET-HELPER-MANIFEST.json.
  No previous passing QA is implied by storing scripts or manifests.

## Before resetting Windows

Prefer keeping drive D intact, or copy these items to trusted external storage
that will not be formatted. A Git clone alone cannot reproduce the existing
exact running QA pipeline:

1. The complete D:\dev\26.4.1 Rust tree, particularly qa, target,
   local original-source fixture data, and current/held candidate evidence.
   Copy the whole tree if practical; don't delete output or cache evidence
   unless its separate guarded retirement has already been verified.
2. The authorized installed original 26.4.1 JAR and its source assets/index
   (usually under the existing XyoLauncher shared versions/assets folders).
   Reinstall/download through the authorized original launcher if necessary;
   these resources are deliberately not in Git.
3. Existing user worlds/saves/options, launcher configuration and local
   XyoLauncher server/version downloads, using a trusted local backup.
   Credentials, Discord webhook secrets, Git auth and personal files are
   deliberately excluded. Reauthenticate/reconfigure privately after reset.
4. Rust toolchain/Cargo offline cache, Java compiler/runtime, PowerShell 7,
   Python (including the installed QA libraries) and GPU/audio drivers.
   Reinstall as needed; local compiler outputs and binaries are not Git data.

## Restore procedure

- If D was preserved, do not overwrite it with a clone. First back up that
  tree and inspect the existing process/receipt states after reconnect.
- If D is clean, clone backup/pre-reset-2026-12-28-tools to a temporary
  folder using authorized Git credentials. Its tools and qa helper paths
  mirror the original project root. It also contains the exact source snapshot.
- Restore the trusted external copy of D:\dev\26.4.1 Rust or reconstruct the
  tree carefully. The in-progress snapshot Cargo.toml, Cargo.lock and src
  belong in qa\milestone-521dev-grouped-jungle-direct-rebase-prestage\native-run
  for the existing candidate-scoped harness, not the canonical Release folder.
- Confirm the current source map and original-source fixture SHA values named
  by source-fixture-fluid-runtime.preview.json. The manifests are only
  references; their associated source TSV/JSON/binary oracle outputs must
  be restored from trusted external storage or reproduced using the authorized
  original local JAR and project test harnesses.
- If old receipts/actual captures/artifacts were lost, establish a new exact
  candidate and run all gates fresh; never invent or reuse old approval
  markers. The guards intentionally fail if prior local dependencies are absent.
- Restore/reconfigure Git and Discord publishing privately. Do not use a
  script to create/submit a checkpoint until its exact independent QA,
  explicit promotion approval and guard are complete. Do not enable cleanup
  or watcher tasks automatically after restore; recheck protected paths,
  receipt state and disk capacity first.

## Exact in-progress status at backup

20.2 is direct Jungle/Cocoa only. Source map:
9896717FE2DD0C8DF0801D3C97D976B73153C5D3481615BF84B2298D93908A43.
Current corrected private executable (not included):
B888B379ACA03BCDB193F8F5ACCA712FE44E7DCC876F65B062B4F9C6C7DFB228.

Original Java comparison verified mega tree source states 475 at old
absolute position and 440 at the actual Normal-world position, with exact
state/RNG/meal/reopen controls. The latest actual run passed the single tree,
blocked group, mega growth and reopen. It stopped before Cocoa placement
at the actual actor fixture. Read-only diagnosis points to a fixture floor
at y=109 overlapping actor feet109.88; production placement rolls back
when the actor pose intersects the world. This diagnosis still needs the
next exact bounded verification and correction. No full 552-test result or
20.2 release approval has been issued. Preserve the failure proof if D
remains available. Resume only after the current machine/setup is ready.

---

No JAR, assets, game binaries, source oracle output datasets, QA raw images,
logs, worlds, credentials or webhook secrets are in this helper backup.
