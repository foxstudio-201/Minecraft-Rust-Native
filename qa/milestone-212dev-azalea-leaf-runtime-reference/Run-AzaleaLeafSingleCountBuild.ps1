$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$prev="$r\qa\milestone-210dev-classic-vines-worldgen-reference\private-single-count-full-exit.txt";$deadline=(Get-Date).AddHours(12);while(!(Test-Path $prev)){if((Get-Date)-gt $deadline){throw 'Prior full timeout'};Start-Sleep 15};if((gc $prev -Raw).Trim() -ne '0'){throw 'Prior full failed'}
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '18.5-single-count-build';if($LASTEXITCODE){exit 1}
Set-Location "$q\visual-single-count-final-run";$env:CARGO_TARGET_DIR="$r\target\azalea-leaf-single-count-private"
cargo build --offline --release *> "$q\private-single-count-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-single-count-build-exit.txt";if($c){exit $c}
$sd="$env:CARGO_TARGET_DIR\release\source-data";if(Test-Path $sd){throw 'Unexpected metadata exists'};Copy-Item -LiteralPath "$r\target\classic-vines-natural-single-count-private\release\source-data" -Destination $sd -Recurse
$src="$r\qa\milestone-211dev-azalea-leaf-lifecycle-reference";$files=@(@("light-2641\states.tsv","profiles\states.tsv"),@("light-2641\ao-states.tsv","profiles\ao-states.tsv"),@("weather-2641\source-weather-height-states.tsv","profiles\source-weather-height-states.tsv"),@("ice-decor-2641\source-ice-decor-shapes.tsv","source-ice-decor-shapes.tsv"),@("ice-decor-2641\source-placement-support.tsv","source-placement-support.tsv"),@("lichen-2641\source-lichen-tools.tsv","source-lichen-tools.tsv"),@("ice-block-2641\source-ice-block-profile.tsv","source-ice-block-profile.tsv"),@("source-decorator-support.tsv","source-decorator-support.tsv"));foreach($e in $files){$a=Join-Path $src $e[1];$b=Join-Path $sd $e[0];if(!(Test-Path $a)){throw "Missing original profile $a"};Copy-Item -LiteralPath $a -Destination $b -Force;if((Get-FileHash $a).Hash -ne (Get-FileHash $b).Hash){throw "Profile mismatch $b"}}
(Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe").Hash|Set-Content "$q\private-single-count-build-hash.txt"
& pwsh -NoProfile -File "$q\Run-AzaleaLeafSingleCountFull.ps1" *> "$q\private-single-count-full.log";if((Get-Content "$q\private-single-count-full-exit.txt").Trim() -ne '0'){throw 'Full test failed'}









