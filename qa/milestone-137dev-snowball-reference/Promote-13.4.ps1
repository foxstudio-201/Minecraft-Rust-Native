$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-137dev-snowball-reference';$focus='qa\milestone-134dev-snowball-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
$old=$contract.sourceIceNeighborLifecycle.verifiedExeSha256
if($contract.sourceIceNeighborLifecycle.checkpoint -ne '13.3-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=(Get-Content "$q\regression-final-stdout.log" -Raw);if($log -notmatch '129 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\snowball-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Snowball QA missing'}
$actual=Get-Content "$focus\native-snowball-proof.txt" -Raw
foreach($v in 'normal_source_world=true','actual_right_click_consume=true','visible_flight_age3=true','save_reopen_active_exact=true','block_hit_remove=true','no_block_damage=true'){if($actual -notmatch $v){throw "Missing $v"}}
$s=Get-Content "$q\private-native-source-test4.log" -Raw;foreach($v in 'source_snowball_trajectory_cases=41 max_error=0','source_snowball_launch_cases=180','source_snowball_collision_cases=126 max_error=0','source_snowball_flow_cases=51 max_error=0','source_snowball_render_cull_cases=32'){if($s -notmatch $v){throw "Missing source $v"}}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-134dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='13.4-dev';verifiedExeSha256=$new;nativeTests=129;sourceTrajectoryCases=41;sourceLaunchCases=180;sourceCollisionCases=126;sourceCurrentCases=51;sourceCullCases=32;runtimeProof=$actual;limitations=@('Mob impact, particles/sound and held right-click repetition not yet implemented.','Original renderer components verified only for current snowball path, not full entity-render parity.')}
$contract|Add-Member -NotePropertyName sourceSnowballProjectile -NotePropertyValue $record
try{Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '13.4-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"
