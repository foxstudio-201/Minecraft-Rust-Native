$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$prev="$r\qa\milestone-179dev-forest-flower-reference\private-catalog-fixed-full-exit.txt";$deadline=(Get-Date).AddHours(12);while(!(Test-Path $prev)){if((Get-Date)-gt $deadline){throw 'Prior full timeout'};Start-Sleep 15};if((gc $prev -Raw).Trim() -ne '0'){throw 'Prior full failed'}
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '17.4-catalog-fixed-build';if($LASTEXITCODE){exit 1}
Set-Location "$q\visual-catalog-fixed-final-run";$env:CARGO_TARGET_DIR="$r\target\forest-flower-worldgen-catalog-fixed-private"
cargo build --offline --release *> "$q\private-catalog-fixed-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-catalog-fixed-build-exit.txt";if($c){exit $c}
$sd="$env:CARGO_TARGET_DIR\release\source-data";if(Test-Path $sd){throw 'Unexpected metadata exists'};Copy-Item -LiteralPath "$r\target\forest-flower-catalog-fixed-private\release\source-data" -Destination $sd -Recurse
(Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe").Hash|Set-Content "$q\private-catalog-fixed-build-hash.txt"
& pwsh -NoProfile -File "$q\Run-ForestFlowersWorldgenCatalogFixedFull.ps1" *> "$q\private-catalog-fixed-full.log";if((Get-Content "$q\private-catalog-fixed-full-exit.txt").Trim() -ne '0'){throw 'Full test failed'}









