$ErrorActionPreference='Stop';Set-Location "$PSScriptRoot\native-run";$env:CARGO_TARGET_DIR='D:\dev\26.4.1 Rust\target\moss-harvest-rebase-private';& cargo check --offline *> "$PSScriptRoot\native-rebase-check.log";$LASTEXITCODE|Set-Content "$PSScriptRoot\native-rebase-check-exit.txt"

