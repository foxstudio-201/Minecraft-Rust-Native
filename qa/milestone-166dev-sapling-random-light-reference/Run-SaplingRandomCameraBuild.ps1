$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
if((Get-Content "$q\private-padded-camera-overlay-check-exit.txt").Trim() -ne '0'){throw 'Overlay check failed'}
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '16.1-camera-build';if($LASTEXITCODE){exit 1}
Set-Location "$q\visual-mean-padded-camera-run";$env:CARGO_TARGET_DIR="$r\target\sapling-random-padded-camera-private"
cargo build --offline --release *> "$q\private-camera-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-camera-build-exit.txt";if($c){exit $c}
$sd="$env:CARGO_TARGET_DIR\release\source-data";if(Test-Path $sd){throw 'Unexpected metadata exists'};Copy-Item -LiteralPath "$r\target\oak-sapling-padded-camera-private\release\source-data" -Destination $sd -Recurse
(Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe").Hash|Set-Content "$q\private-camera-build-hash.txt"
& pwsh -NoProfile -File "$q\Run-SaplingRandomCameraFull.ps1" *> "$q\private-camera-full.log";if((Get-Content "$q\private-camera-full-exit.txt").Trim() -ne '0'){throw 'Full test failed'}

