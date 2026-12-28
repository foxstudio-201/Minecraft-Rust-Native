$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-159dev-fern-generation-reference';$focus='qa\milestone-154dev-fern-worldgen-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceFernLifecycle.verifiedExeSha256
if($contract.sourceFernLifecycle.checkpoint -ne '15.3-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '186 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\fern-worldgen-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual lichen QA missing'}
$actual=Get-Content "$focus\native-fern-worldgen-proof.txt" -Raw;foreach($v in 'normal_source_world=true','generator_v23=true','actual_natural_small_and_large_fern=true','original_weighted_fern_features=true','source_rtree_tie_selection=true','no_manual_placement=true','support_removal_pair=true','save_reopen_exact=true'){if($actual -notmatch $v){throw "Missing $v"}}
$entries=@(@{file="source-biome-rtree-order.tsv";hash="04438F1FCB2131F5797BCA51F12EBDB2D9C5BD5AC2B5D1B0CAB83B496E2082AB";old=$null})
foreach($e in $entries){$staged="target\stage-04\release\source-data\$($e.file)";$dst="target\release\source-data\$($e.file)";if((Get-FileHash $staged).Hash -ne $e.hash){throw "Candidate file mismatch $($e.file)"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Canonical old metadata mismatch $dst"}}else{if(Test-Path $dst){throw "Unexpected existing metadata $dst"}}}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-154dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory "$rollback\source-data"|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
foreach($e in $entries){if($e.old){$dst="$rollback\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\release\source-data\$($e.file)" -Destination $dst}}
$record=[ordered]@{checkpoint='15.4-dev';verifiedExeSha256=$new;nativeTests=186;generator='overworld_source_fern_v23';sourceDirectRuns=1280;sourceDirectWrites=52468;sourceCombinedTraces=256;sourceCombinedFernStates=142;sourceCombinedChangedCells=66423;sourceStage9Indices=@(61,63,43,14);sourceBiomeRTreeLeaves=7595;sourceBiomeRTreeSequence=4096;sourceTieHistoryRows=5;sourceRTreeOrderSha256='04438F1FCB2131F5797BCA51F12EBDB2D9C5BD5AC2B5D1B0CAB83B496E2082AB';legacyV22BorderCells=196608;runtimeProof=$actual;limitations=@('Four original fern-bearing stage9 placed-feature profiles verified. Tree and flower features remain in development.','v23 restores original RTree tie traversal and previous-result semantics; old generator v22 and earlier preserved. Current exact leaf traversal is not yet optimized.') }
$contract|Add-Member -NotePropertyName sourceFernGeneration -NotePropertyValue $record
try{
 foreach($e in $entries){$dst="target\release\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\stage-04\release\source-data\$($e.file)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Installed metadata mismatch $dst"}}
 Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8
}catch{
 Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force
 foreach($e in $entries){if($e.old){Copy-Item -LiteralPath "$rollback\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force}else{$p="target\release\source-data\$($e.file)";if(Test-Path $p){if((Get-FileHash $p).Hash -eq $e.hash){Remove-Item -LiteralPath $p}}}};throw
}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '15.4-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"














