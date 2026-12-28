$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-139dev-wide-native-id';$focus='qa\milestone-135dev-wide-registry-live-final'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceSnowballProjectile.verifiedExeSha256
if($contract.sourceSnowballProjectile.checkpoint -ne '13.4-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '130 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
$actual=Get-Content "$focus\native-source-wide-registry-proof.txt" -Raw
foreach($v in 'source_block_states=37840','source_items=1686','native_id_bits=32','legacy_ids_preserved=true','source_registry_loaded=true'){if($actual -notmatch $v){throw "Missing $v"}}
if((Get-Content "$q\private-full-unique-stdout.log" -Raw) -notmatch '130 passed; 0 failed'){throw 'Missing private exact-registry regression'}
$hash='C7EAC9F74DE811CA8F01E9A8D5B46430EB74B616E3116FD087ACE19810FEFBF0'
$rel='source-data\state-registry-2641\source-native-state-ids.tsv';$staged="target\stage-04\release\$rel";$dest="target\release\$rel";if((Get-FileHash $staged).Hash -ne $hash -or (Test-Path $dest)){throw 'Wrong source registry metadata'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-135dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='13.5-dev';verifiedExeSha256=$new;nativeTests=130;sourceRegistrySha256=$hash;nativeIdBits=32;sourceBlocks=37840;sourceItems=1686;legacyIdsPreserved=$true;glowLichenAll128PackedRoundtrip=$true;runtimeProof=$actual;limitations=@('37,840 states indexed exactly, not universally playable.','New source-wide IDs are a foundation; actual glow lichen gameplay is separate next checkpoint.','Original local Mojang metadata required, no bundled JAR.')}
$contract|Add-Member -NotePropertyName sourceWideStateRegistry -NotePropertyValue $record
try{New-Item -ItemType Directory (Split-Path $dest) -Force|Out-Null;Copy-Item -LiteralPath $staged -Destination $dest;if((Get-FileHash $dest).Hash -ne $hash){throw 'Installed metadata mismatch'};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '13.5-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"
