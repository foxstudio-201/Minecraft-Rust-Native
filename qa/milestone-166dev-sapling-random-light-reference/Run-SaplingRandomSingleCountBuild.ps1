$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot

& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '16.1-single-count-build';if($LASTEXITCODE){exit 1}
Set-Location "$q\visual-single-count-final-run";$env:CARGO_TARGET_DIR="$r\target\sapling-random-single-count-private"
cargo build --offline --release *> "$q\private-single-count-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-single-count-build-exit.txt";if($c){exit $c}
$sd="$env:CARGO_TARGET_DIR\release\source-data";if(Test-Path $sd){throw 'Unexpected metadata exists'};Copy-Item -LiteralPath "$r\target\sapling-random-wide-item-private\release\source-data" -Destination $sd -Recurse
(Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe").Hash|Set-Content "$q\private-single-count-build-hash.txt"
& pwsh -NoProfile -File "$q\Run-SaplingRandomSingleCountFull.ps1" *> "$q\private-single-count-full.log";if((Get-Content "$q\private-single-count-full-exit.txt").Trim() -ne '0'){throw 'Full test failed'}



