$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$expected='0F1AD365333B3BF50EBD38DDDE15A3850C6D9E0C0B8353FE57F449851E94D30F';if((Get-FileHash "$r\target\moss-harvest-rebase-private\release\xyocraft2641.exe").Hash -ne $expected){throw '17.7 exact private verified prerequisite missing'}
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '17.8-moss-vegetation-build';if($LASTEXITCODE){exit 1}
Set-Location "$q\native-run";$env:CARGO_TARGET_DIR="$r\target\moss-vegetation-rebase-private"
cargo build --offline --release *> "$q\private-rebase-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-rebase-build-exit.txt";if($c){exit $c}
$sd="$env:CARGO_TARGET_DIR\release\source-data";if(!(Test-Path $sd)){Copy-Item -LiteralPath "$r\target\moss-harvest-rebase-private\release\source-data" -Destination $sd -Recurse}
$manifest=gc "$q\source-fixture-rebase.json" -Raw|ConvertFrom-Json;foreach($e in $manifest.candidateMetadata){$origin=Join-Path $r $e.source;$dest=Join-Path $sd $e.file;if((Get-FileHash $origin).Hash -ne $e.sha256){throw "Source metadata mismatch $origin"};Copy-Item -LiteralPath $origin -Destination $dest -Force;if((Get-FileHash $dest).Hash -ne $e.sha256){throw 'Metadata install mismatch'}}
(Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe").Hash|Set-Content "$q\private-rebase-build-hash.txt"
& pwsh -NoProfile -File "$q\Run-RebaseFull.ps1" *> "$q\private-rebase-full.log";if((Get-Content "$q\private-rebase-full-exit.txt").Trim() -ne '0'){throw 'Full test failed'}











& pwsh -NoProfile -File "$q\Run-InstalledPreflight.ps1";if($LASTEXITCODE){exit $LASTEXITCODE}


