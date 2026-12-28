$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-140dev-glow-lichen-reference';$focus='qa\milestone-136dev-lichen-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceWideStateRegistry.verifiedExeSha256
if($contract.sourceWideStateRegistry.checkpoint -ne '13.5-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '135 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\lichen-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual lichen QA missing'}
$actual=Get-Content "$focus\native-lichen-proof.txt" -Raw;foreach($v in 'normal_source_world=true','actual_right_click_multiface=true','source_item_ids_wide=true','save_reopen_exact=true','source_shears_two_drops=true','durability_one=true'){if($actual -notmatch $v){throw "Missing $v"}}
$entries=Get-Content "$q\13.6-metadata.json" -Raw|ConvertFrom-Json
foreach($e in $entries){$staged="target\stage-04\release\source-data\$($e.file)";$dst="target\release\source-data\$($e.file)";if((Get-FileHash $staged).Hash -ne $e.hash){throw "Candidate file mismatch $($e.file)"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Canonical old metadata mismatch $dst"}}else{if(Test-Path $dst){throw "Unexpected existing metadata $dst"}}}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-136dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory "$rollback\source-data"|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
foreach($e in $entries){if($e.old){$dst="$rollback\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\release\source-data\$($e.file)" -Destination $dst}}
$record=[ordered]@{checkpoint='13.6-dev';verifiedExeSha256=$new;nativeTests=135;lichenStates=128;models=64;quads=396;sourceSurvival=8192;sourceSupportRemoval=768;sourceOrientation=135;sourcePlacementContexts=1920;sourceMining=384;sourceShearsBars=238;sourceLightingProfiles=449;sourceLightPairs=1209606;nativeWideSave=79;runtimeProof=$actual;limitations=@('Natural stage9 lichen generation separate next checkpoint.','Shears other blocks, fluid bucket and arbitrary flowing-water interactions still deferred.','No claim of all 37,840 states playable.')}
$contract|Add-Member -NotePropertyName sourceGlowLichenGameplay -NotePropertyValue $record
try{
 foreach($e in $entries){$dst="target\release\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\stage-04\release\source-data\$($e.file)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Installed metadata mismatch $dst"}}
 Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8
}catch{
 Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force
 foreach($e in $entries){if($e.old){Copy-Item -LiteralPath "$rollback\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force}};throw
}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '13.6-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"
