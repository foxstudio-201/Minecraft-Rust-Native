$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase 'cactus-contact-visual-check';if($LASTEXITCODE){exit 1}
$env:CARGO_TARGET_DIR="$r\target\cactus-runtime-private";Set-Location "$q\native-run"
cargo check --offline --release *> "$q\private-player-contact-visual-check.log";$LASTEXITCODE|Set-Content "$q\private-player-contact-visual-check-exit.txt"
