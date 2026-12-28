$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
if((Get-Content "$q\private-wide-item-check-exit.txt").Trim() -ne '0'){throw 'Overlay check failed'}
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '16.1-wide-item-build';if($LASTEXITCODE){exit 1}
Set-Location "$q\visual-wide-item-final-run";$env:CARGO_TARGET_DIR="$r\target\sapling-random-wide-item-private"
cargo build --offline --release *> "$q\private-wide-item-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-wide-item-build-exit.txt";if($c){exit $c}
$sd="$env:CARGO_TARGET_DIR\release\source-data";if(Test-Path $sd){throw 'Unexpected metadata exists'};Copy-Item -LiteralPath "$r\target\oak-sapling-wide-item-private\release\source-data" -Destination $sd -Recurse
(Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe").Hash|Set-Content "$q\private-wide-item-build-hash.txt"
& pwsh -NoProfile -File "$q\Run-SaplingRandomWideItemFull.ps1" *> "$q\private-wide-item-full.log";if((Get-Content "$q\private-wide-item-full-exit.txt").Trim() -ne '0'){throw 'Full test failed'}


