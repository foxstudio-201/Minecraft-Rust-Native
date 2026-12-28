# Hold canonical promotions while user-reported leaf visual issue is under source audit.
$leafVisualHold='D:\dev\26.4.1 Rust\qa\leaf-visual-audit-hold.json'
while(Test-Path -LiteralPath $leafVisualHold){Start-Sleep -Seconds 15}
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-163dev-beehive-oak-reference';$focus='qa\milestone-158dev-hive-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
& pwsh -NoProfile -File 'D:\dev\26.4.1 Rust\tools\visual-qa\Assert-ReviewedCheckpoint.ps1' -Checkpoint '15.8-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw "Visual/content gate not approved"}

$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceFallenOak.verifiedExeSha256
if($contract.sourceFallenOak.checkpoint -ne '15.7-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '203 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\hive-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual fallen oak QA missing'}
$actual=Get-Content "$focus\native-source-hive-proof.txt" -Raw;foreach($v in "normal_source_world=true","native_payload_save_reopen_exact=true","source_nest_state_south_honey0=true","direct_source_beehive_oak_feature=true","occupied_block_removal_deferred=true"){if($actual -notmatch $v){throw "Missing $v"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='E026B9863CC1975E539A6BDE7EF0397031A07EF88FC3E7E9411889E3773DCFD5';old='6470BC891EA86723FFCDBD60CFBD7537A166C13A9080DAE93C057119E5DDEBCB'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='40482084ABFF54C4D556B0408CA48A6B65360918B805FCB6A7B66FF12926E83B';old='B4376E88AF2E057C96A2988485F7810C8E33E98602BEDBE8D3495FB1C7DA8021'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='881DAAF4DC3A537EAF8C203E3CFC66CFE2382878EFC3D7AFDF4C21AE62193FF3';old='063077D30D17117FDDBC9238071FFD51F894698B964858B08712BCD4C13779C7'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='6D5248FA94005468DD5F25837ACE652B160EABF5F552C8B788DB1A2635BDB419';old='EC5EA80B3B52E1798F82C9B49DB14A6D823874785165BAAC8DB475533C9F441C'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='BD159F7CC41D77FEFA1CB996A6889E97B5D468EE52345DDEA85535CAFDA17EAC';old='1CBC86CC847DAA619C71B8B7C8285D639FF4137202BDCF856059A4F415EFF50A'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='5FD0E48E33801D42E8823336C5D481DCB6140EB95EB176E2D58D53CFCE3B9244';old='D1F59DD300D1B72C509FCB44F845DC30609D0800E2D9F87736E6E7F4C0B4C97B'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='1270903ABCEAEBEABB93E94B0476B171EDF4AAEAF57ACDA5D0C5F3628432DBA7';old='ECB172F19020FAFDEC8321EE3666AD1A1C21EB5E3D1B2C0F98ACC4A8D711E717'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='8EC32E6B172352E3DDBD4D333CBFCB1B9EC42100613AF7FED30E457843D5164E';old='6AC986A567C7E0BB6A01F7A3DCA9FCEB53E49A2651FC5F2073CE11003B8EB8FD'}
)
foreach($e in $entries){$staged="target\stage-04\release\source-data\$($e.file)";$dst="target\release\source-data\$($e.file)";if((Get-FileHash $staged).Hash -ne $e.hash){throw "Candidate file mismatch $($e.file)"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Canonical old metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected canonical metadata $dst"}}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-158dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory "$rollback\source-data"|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
foreach($e in $entries){if($e.old){$dst="$rollback\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\release\source-data\$($e.file)" -Destination $dst}}
$record=[ordered]@{checkpoint='15.8-dev';verifiedExeSha256=$new;nativeTests=203;originalBeeDecoratedOakRuns=1792;originalBeeDecoratedOakWrites=150240;originalGeneratedNests=71;originalPlainsSelectorRuns=1920;originalPlainsSelectorWrites=165201;originalPlainsPlacedRuns=2560;originalPlainsPlacedWrites=13527;sourceHiveStates=48;sourceDecoratorProfiles=558;sourceLightPairs=1868184;runtimeProof=$actual;limitations=@('Exact bee-decorated oak and Plains selector source data verified; natural worldgen selector not enabled at this checkpoint.','Original generated occupant NBT/timers preserved; active bee AI, release, honey production and occupied nest removal remain deferred and are not silently simulated.')}
$contract|Add-Member -NotePropertyName sourceBeehiveOak -NotePropertyValue $record
try{foreach($e in $entries){$dst="target\release\source-data\$($e.file)";Copy-Item -LiteralPath "target\stage-04\release\source-data\$($e.file)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Installed metadata mismatch $dst"}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;foreach($e in $entries){if($e.old){Copy-Item -LiteralPath "$rollback\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force}else{$p="target\release\source-data\$($e.file)";if(Test-Path $p){if((Get-FileHash $p).Hash -eq $e.hash){Remove-Item -LiteralPath $p}}}};throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '15.8-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"

