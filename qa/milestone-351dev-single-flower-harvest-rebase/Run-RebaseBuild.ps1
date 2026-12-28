$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$expected='6C7E5029205A3AFF807E095E74F010D7255D86F2D0959E62312DDCE1F018FD21';if((Get-FileHash "$r\target\release\xyocraft2641.exe").Hash -ne $expected){throw '17.4.3 not canonical'}
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '17.5-rebase-build';if($LASTEXITCODE){exit 1}
Set-Location "$q\native-run";$env:CARGO_TARGET_DIR="$r\target\single-flower-harvest-rebase-private"
cargo build --offline --release *> "$q\private-rebase-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-rebase-build-exit.txt";if($c){exit $c}
$sd="$env:CARGO_TARGET_DIR\release\source-data";if(Test-Path $sd){throw 'Unexpected metadata exists'};Copy-Item -LiteralPath "$r\target\release\source-data" -Destination $sd -Recurse
$files=@(@("light-2641\states.tsv","profiles\states.tsv"),@("light-2641\ao-states.tsv","profiles\ao-states.tsv"),@("weather-2641\source-weather-height-states.tsv","profiles\source-weather-height-states.tsv"),@("ice-decor-2641\source-ice-decor-shapes.tsv","source-ice-decor-shapes.tsv"),@("ice-decor-2641\source-placement-support.tsv","source-placement-support.tsv"),@("lichen-2641\source-lichen-tools.tsv","source-lichen-tools.tsv"),@("ice-block-2641\source-ice-block-profile.tsv","source-ice-block-profile.tsv"),@("source-decorator-support.tsv","source-decorator-support.tsv"));foreach($e in $files){$origin=Join-Path "$r\qa\milestone-182dev-single-flower-reference" $e[1];$dst=Join-Path $sd $e[0];if(!(Test-Path $origin)){throw "Missing original source profile $origin"};Copy-Item -LiteralPath $origin -Destination $dst -Force;if((Get-FileHash $origin).Hash -ne (Get-FileHash $dst).Hash){throw "Source profile copy mismatch $dst"}}
(Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe").Hash|Set-Content "$q\private-rebase-build-hash.txt"
& pwsh -NoProfile -File "$q\Run-RebaseFull.ps1" *> "$q\private-rebase-full.log";if((Get-Content "$q\private-rebase-full-exit.txt").Trim() -ne '0'){throw 'Full test failed'}










