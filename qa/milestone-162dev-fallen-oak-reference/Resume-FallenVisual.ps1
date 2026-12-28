$ErrorActionPreference='Stop'
$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-162dev-fallen-oak-reference"
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '15.7-reconnect';if($LASTEXITCODE){exit 1}
Set-Location "$p\visual-corrected-run";$env:CARGO_TARGET_DIR="$r\target\fallen-oak-visual-private"
cargo build --offline --release *> "$p\private-visual-build-reconnect.log";$c=$LASTEXITCODE;$c|Set-Content "$p\private-visual-build-exit.txt";if($c){exit $c}
$dst="$env:CARGO_TARGET_DIR\release\source-data";if(!(Test-Path $dst)){Copy-Item -LiteralPath "$r\target\fallen-oak-private\release\source-data" -Destination $dst -Recurse};Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe"|Out-File "$p\private-visual-build-hash.txt"
& pwsh -NoProfile -File "$p\Run-FallenVisualFull.ps1" *> "$p\private-visual-full.log";exit $LASTEXITCODE
