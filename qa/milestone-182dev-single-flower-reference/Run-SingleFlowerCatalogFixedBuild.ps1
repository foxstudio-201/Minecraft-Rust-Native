$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$prev="$r\qa\milestone-180dev-forest-flower-worldgen-reference\private-catalog-fixed-full-exit.txt";$deadline=(Get-Date).AddHours(12);while(!(Test-Path $prev)){if((Get-Date)-gt $deadline){throw 'Prior full timeout'};Start-Sleep 15};if((gc $prev -Raw).Trim() -ne '0'){throw 'Prior full failed'}
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '17.5-catalog-fixed-build';if($LASTEXITCODE){exit 1}
Set-Location "$q\visual-catalog-fixed-final-run";$env:CARGO_TARGET_DIR="$r\target\single-flower-catalog-fixed-private"
cargo build --offline --release *> "$q\private-catalog-fixed-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-catalog-fixed-build-exit.txt";if($c){exit $c}
$sd="$env:CARGO_TARGET_DIR\release\source-data";if(Test-Path $sd){throw 'Unexpected metadata exists'};Copy-Item -LiteralPath "$r\target\forest-flower-worldgen-catalog-fixed-private\release\source-data" -Destination $sd -Recurse
$files=@(@("light-2641\states.tsv","profiles\states.tsv"),@("light-2641\ao-states.tsv","profiles\ao-states.tsv"),@("weather-2641\source-weather-height-states.tsv","profiles\source-weather-height-states.tsv"),@("ice-decor-2641\source-ice-decor-shapes.tsv","source-ice-decor-shapes.tsv"),@("ice-decor-2641\source-placement-support.tsv","source-placement-support.tsv"),@("lichen-2641\source-lichen-tools.tsv","source-lichen-tools.tsv"),@("ice-block-2641\source-ice-block-profile.tsv","source-ice-block-profile.tsv"),@("source-decorator-support.tsv","source-decorator-support.tsv"));foreach($e in $files){$origin=Join-Path $q $e[1];$dst=Join-Path $sd $e[0];if(!(Test-Path $origin)){throw "Missing original source profile $origin"};Copy-Item -LiteralPath $origin -Destination $dst -Force;if((Get-FileHash $origin).Hash -ne (Get-FileHash $dst).Hash){throw "Source profile copy mismatch $dst"}}
(Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe").Hash|Set-Content "$q\private-catalog-fixed-build-hash.txt"
& pwsh -NoProfile -File "$q\Run-SingleFlowerCatalogFixedFull.ps1" *> "$q\private-catalog-fixed-full.log";if((Get-Content "$q\private-catalog-fixed-full-exit.txt").Trim() -ne '0'){throw 'Full test failed'}









