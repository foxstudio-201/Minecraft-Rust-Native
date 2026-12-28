$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-136dev-ice-neighbor-reference';$focus='qa\milestone-133dev-ice-neighbor-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$old='EBF5A6E61C695BC46BC30B3AC10BD6AC9C6E070E095F3DC3E4568C8C7F2791EC';$new=(Get-FileHash $candidate).Hash
if((Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '123 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\ice-neighbor-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual ice neighbor QA missing'}
$actual=Get-Content "$focus\native-ice-neighbor-proof.txt" -Raw
foreach($v in 'normal_source_world=true','snow_support_removed_air=true','dry_crystal_support_removed_air=true','wet_crystal_support_removed_source_water=true','no_drop=true','save_reopen=true'){if($actual -notmatch $v){throw "Missing $v"}}
$s=Get-Content "$q\private-source-test2.log" -Raw;$cross=Get-Content "$q\private-cross-chunk-test1.log" -Raw
if($s -notmatch 'source_ice_neighbor_actual_cases=120 unsupported_ice=40 wet_restore_source_water=true' -or $cross -notmatch 'source_ice_support_faces=12 rejected=6 cross_chunk=true source_emission_4_native_light_reset=true no_drop_duplicate=true save_reopen=true'){throw 'Missing source neighbor checks'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-133dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
$record=[ordered]@{checkpoint='13.3-dev';verifiedExeSha256=$new;nativeTests=123;sourceNeighborCases=160;nativeExactCases=120;regularIceDeferredCases=40;sourceAllFacePlacementCases=12;rejectedCases=6;sourceEmission=4;crossChunk=$true;noDuplicateDrop=$true;runtimeProof=$actual;limitations=@('Ordinary ice not yet implemented; 40 reference scenarios involving it remain deferred.','Native source support profile covers current implemented states only.','Snowball throw and entire vanilla game still incremental.')}
$contract|Add-Member -NotePropertyName sourceIceNeighborLifecycle -NotePropertyValue $record
try{Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '13.3-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"
