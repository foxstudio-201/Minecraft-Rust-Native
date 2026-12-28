$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$expected='8F1C24FE1735533E33220BCB2DD3DB84E5E5C00D333BC76EC3B7ED0B34C90F87';if((Get-FileHash "$r\target\moss-vegetation-rebase-private\release\xyocraft2641.exe").Hash -ne $expected){throw '17.8 exact source candidate missing'}
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '17.9-pale-carpet-build';if($LASTEXITCODE){exit 1}
Set-Location "$q\native-run";$env:CARGO_TARGET_DIR="$r\target\pale-carpet-rebase-private"
cargo build --offline --release *> "$q\private-rebase-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-rebase-build-exit.txt";if($c){exit $c}
$sd="$env:CARGO_TARGET_DIR\release\source-data";if(!(Test-Path $sd)){Copy-Item -LiteralPath "$r\target\moss-vegetation-rebase-private\release\source-data" -Destination $sd -Recurse}
$manifest=gc "$q\source-fixture-rebase.json" -Raw|ConvertFrom-Json;foreach($e in $manifest.candidateMetadata){$origin=Join-Path $r $e.source;$dest=Join-Path $sd $e.file;if((Get-FileHash $origin).Hash -ne $e.sha256){throw "Source metadata mismatch $origin"};Copy-Item -LiteralPath $origin -Destination $dest -Force;if((Get-FileHash $dest).Hash -ne $e.sha256){throw 'Metadata install mismatch'}}
(Get-FileHash "$env:CARGO_TARGET_DIR\release\xyocraft2641.exe").Hash|Set-Content "$q\private-rebase-build-hash.txt"
& pwsh -NoProfile -File "$q\Run-RebaseFull.ps1" *> "$q\private-rebase-full.log";if((Get-Content "$q\private-rebase-full-exit.txt").Trim() -ne '0'){throw 'Full test failed'}











& pwsh -NoProfile -File "$q\Run-InstalledPreflight.ps1";if($LASTEXITCODE){exit $LASTEXITCODE}



