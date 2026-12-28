# Hold canonical promotions while user-reported leaf visual issue is under source audit.
$leafVisualHold='D:\dev\26.4.1 Rust\qa\leaf-visual-audit-hold.json'
while(Test-Path -LiteralPath $leafVisualHold){Start-Sleep -Seconds 15}
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-164dev-plains-tree-worldgen-reference';$focus='qa\milestone-159dev-plains-tree-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
& pwsh -NoProfile -File 'D:\dev\26.4.1 Rust\tools\visual-qa\Assert-ReviewedCheckpoint.ps1' -Checkpoint '15.9-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw "Visual/content gate not approved"}

$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceBeehiveOak.verifiedExeSha256
if($contract.sourceBeehiveOak.checkpoint -ne '15.8-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '205 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\plains-tree-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual fallen oak QA missing'}
$actual=Get-Content "$focus\native-plains-tree-proof.txt" -Raw;foreach($v in "normal_source_world=true","natural_source_stage9_index55=true","natural_tree_cross_chunk=true","log_states=5","leaf_states=54","diagnostic_platform=false","save_reopen_exact=true"){if($actual -notmatch $v){throw "Missing $v"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='E026B9863CC1975E539A6BDE7EF0397031A07EF88FC3E7E9411889E3773DCFD5';old='E026B9863CC1975E539A6BDE7EF0397031A07EF88FC3E7E9411889E3773DCFD5'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='40482084ABFF54C4D556B0408CA48A6B65360918B805FCB6A7B66FF12926E83B';old='40482084ABFF54C4D556B0408CA48A6B65360918B805FCB6A7B66FF12926E83B'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='881DAAF4DC3A537EAF8C203E3CFC66CFE2382878EFC3D7AFDF4C21AE62193FF3';old='881DAAF4DC3A537EAF8C203E3CFC66CFE2382878EFC3D7AFDF4C21AE62193FF3'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='6D5248FA94005468DD5F25837ACE652B160EABF5F552C8B788DB1A2635BDB419';old='6D5248FA94005468DD5F25837ACE652B160EABF5F552C8B788DB1A2635BDB419'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='BD159F7CC41D77FEFA1CB996A6889E97B5D468EE52345DDEA85535CAFDA17EAC';old='BD159F7CC41D77FEFA1CB996A6889E97B5D468EE52345DDEA85535CAFDA17EAC'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='5FD0E48E33801D42E8823336C5D481DCB6140EB95EB176E2D58D53CFCE3B9244';old='5FD0E48E33801D42E8823336C5D481DCB6140EB95EB176E2D58D53CFCE3B9244'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='1270903ABCEAEBEABB93E94B0476B171EDF4AAEAF57ACDA5D0C5F3628432DBA7';old='1270903ABCEAEBEABB93E94B0476B171EDF4AAEAF57ACDA5D0C5F3628432DBA7'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='8EC32E6B172352E3DDBD4D333CBFCB1B9EC42100613AF7FED30E457843D5164E';old='8EC32E6B172352E3DDBD4D333CBFCB1B9EC42100613AF7FED30E457843D5164E'}
)
foreach($e in $entries){$staged="target\stage-04\release\source-data\$($e.file)";$dst="target\release\source-data\$($e.file)";if((Get-FileHash $staged).Hash -ne $e.hash){throw "Candidate file mismatch $($e.file)"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Canonical old metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected canonical metadata $dst"}}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-159dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory "$rollback\source-data"|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
foreach($e in $entries){if($e.old){$dst="$rollback\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\release\source-data\$($e.file)" -Destination $dst}}
$record=[ordered]@{checkpoint='15.9-dev';verifiedExeSha256=$new;nativeTests=205;normalGenerator='overworld_source_plains_trees_v24';sourceNaturalTreeFeatureIndex=55;sourceCombinedChangedCells=18688;sourceCombinedTreeStates=118;sourceTreeTraces=24;sourceGrassTraces=68;sourceLeafRequests=113;deduplicatedLeafTicks=49;sourceNaturalTreeLogs=5;sourceNaturalLeaves=54;oldV23BorderCells=196608;runtimeProof=$actual;limitations=@('Natural Plains tree feature and original ordering now enabled for new Normal worlds. Other vanilla biome tree selectors/trees are still incomplete. Existing v23 world generator stays pinned.','Original generated bee nest payload persists, while bee AI/release/honey remains deferred.')}
$contract|Add-Member -NotePropertyName sourcePlainsTreeWorldgen -NotePropertyValue $record
try{foreach($e in $entries){$dst="target\release\source-data\$($e.file)";Copy-Item -LiteralPath "target\stage-04\release\source-data\$($e.file)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Installed metadata mismatch $dst"}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;foreach($e in $entries){if($e.old){Copy-Item -LiteralPath "$rollback\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force}else{$p="target\release\source-data\$($e.file)";if(Test-Path $p){if((Get-FileHash $p).Hash -eq $e.hash){Remove-Item -LiteralPath $p}}}};throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '15.9-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"


