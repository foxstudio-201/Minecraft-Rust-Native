$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q="$r\qa\milestone-162dev-fallen-oak-reference"
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '15.7-cutout-source-mips';if($LASTEXITCODE){exit 1}
Set-Location "$q\visual-mip-corrected-run";$env:CARGO_TARGET_DIR="$r\target\fallen-oak-visual-mip-private"
cargo build --offline --release *> "$q\private-mip-visual-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-mip-visual-build-exit.txt";if($c){exit $c}
$dst="$env:CARGO_TARGET_DIR\release\source-data";if(!(Test-Path $dst)){Copy-Item -LiteralPath "$r\target\fallen-oak-private\release\source-data" -Destination $dst -Recurse};Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe"|Out-File "$q\private-mip-visual-build-hash.txt"
