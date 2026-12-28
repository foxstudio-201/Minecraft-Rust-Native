$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-148dev-pointed-worldgen-reference';$focus='qa\milestone-143dev-pointed-gen-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceDripstoneClusterGeneration.verifiedExeSha256
if($contract.sourceDripstoneClusterGeneration.checkpoint -ne '14.2-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '157 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\pointed-gen-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual lichen QA missing'}
$actual=Get-Content "$focus\native-pointed-gen-proof.txt" -Raw;foreach($v in 'normal_source_world=true','generator_v19=true','new_since_v18=true','no_manual_formation_edits=true','save_reopen_exact=true'){if($actual -notmatch $v){throw "Missing $v"}}
$entries=@(@{file="pointed-gen-2641\source-pointed-solid.tsv";hash="FD10667CA03FF5099A09FB17E2F793E7C955C8C1326345D533C0113E3EC336F1";old=$null})
foreach($e in $entries){$staged="target\stage-04\release\source-data\$($e.file)";$dst="target\release\source-data\$($e.file)";if((Get-FileHash $staged).Hash -ne $e.hash){throw "Candidate file mismatch $($e.file)"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Canonical old metadata mismatch $dst"}}else{if(Test-Path $dst){throw "Unexpected existing metadata $dst"}}}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-143dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory "$rollback\source-data"|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
foreach($e in $entries){if($e.old){$dst="$rollback\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\release\source-data\$($e.file)" -Destination $dst}}
$record=[ordered]@{checkpoint='14.3-dev';verifiedExeSha256=$new;nativeTests=157;generator='overworld_source_pointed_dripstone_v19';sourceStage=7;sourceFeatureIndex=9;sourceDirectCases=40;sourceDirectCells=75;sourceCombinedOriginTraces=48;sourceCombinedCells=49240;sourcePointedCells=311;oldV18BorderCells=196608;runtimeProof=$actual;limitations=@('Other stage7 and vegetation features are not yet complete.','Complete vanilla worldgen, structures and mobs remain ongoing.','Diagnostic glowstone illuminates source formation without editing it.')}
$contract|Add-Member -NotePropertyName sourcePointedDripstoneGeneration -NotePropertyValue $record
try{
 foreach($e in $entries){$dst="target\release\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\stage-04\release\source-data\$($e.file)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Installed metadata mismatch $dst"}}
 Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8
}catch{
 Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force
 foreach($e in $entries){if($e.old){Copy-Item -LiteralPath "$rollback\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force}};throw
}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '14.3-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"





