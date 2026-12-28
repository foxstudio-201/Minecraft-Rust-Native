$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-159dev-fern-generation-reference';$prior='qa\milestone-158dev-fern-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceFernLifecycle.checkpoint -ne '15.3-dev' -or $contract.sourceFernLifecycle.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '15.3 canonical required'}
if((Get-Content "$q\private-fern-gen-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-fern-gen-full-stdout.log" -Raw) -notmatch '186 passed; 0 failed' -or (Get-Content "$q\private-fern-gen-focused-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Private pointed source/gameplay proof incomplete'}
$files=@('grass_gen.rs','main.rs','world.rs','worldgen.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private lichen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
if((Get-Content "$q\private-rtree-history-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-rtree-history-stdout.log" -Raw) -notmatch 'known_tie_history_rows=5'){throw 'Source RTree tie history proof missing'}
$metadata="$q\source-biome-rtree-order.tsv";$dest='target\stage-04\release\source-data\source-biome-rtree-order.tsv';$expected='04438F1FCB2131F5797BCA51F12EBDB2D9C5BD5AC2B5D1B0CAB83B496E2082AB';if((Get-FileHash $metadata).Hash -ne $expected -or (Test-Path $dest)){throw 'Unexpected source RTree metadata baseline'}
$backup="$q\active-before-fern-generation";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}













Copy-Item -LiteralPath $metadata -Destination $dest;if((Get-FileHash $dest).Hash -ne $expected){throw "Applied source RTree metadata mismatch"}
