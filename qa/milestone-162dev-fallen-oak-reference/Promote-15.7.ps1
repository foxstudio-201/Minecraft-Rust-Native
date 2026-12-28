# Hold canonical promotions while user-reported leaf visual issue is under source audit.
$leafVisualHold='D:\dev\26.4.1 Rust\qa\leaf-visual-audit-hold.json'
while(Test-Path -LiteralPath $leafVisualHold){Start-Sleep -Seconds 15}
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-162dev-fallen-oak-reference';$focus='qa\milestone-157dev-fallen-oak-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
& pwsh -NoProfile -File 'D:\dev\26.4.1 Rust\tools\visual-qa\Assert-ReviewedCheckpoint.ps1' -Checkpoint '15.7-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw "Visual/content gate not approved"}

$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceFancyOak.verifiedExeSha256
if($contract.sourceFancyOak.checkpoint -ne '15.6-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '198 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\fallen-oak-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual fallen oak QA missing'}
$actual=Get-Content "$focus\native-fallen-oak-proof.txt" -Raw;foreach($v in 'normal_source_world=true','diagnostic_platform=true','direct_source_fallen_oak_feature=true','natural_selector_not_enabled=true','save_reopen_exact=true','removing_stump_removes_vines=true','mushroom_preserved=true'){if($actual -notmatch $v){throw "Missing $v"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='6470BC891EA86723FFCDBD60CFBD7537A166C13A9080DAE93C057119E5DDEBCB';old='29080B6A42906A4C063CDA77AF03363AD2A8A3A0C7F95C6FA0A2024EB90DD63E'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='B4376E88AF2E057C96A2988485F7810C8E33E98602BEDBE8D3495FB1C7DA8021';old='FB11A8D3E71472386D8087C657264EC15B5695AA7F5A50EAE41A23535BF0080A'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='063077D30D17117FDDBC9238071FFD51F894698B964858B08712BCD4C13779C7';old='CA3AE560C6F45E1F08D9A41AB9C17DA4BC0CEF50B6362B639FED2556C9AB98E3'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='EC5EA80B3B52E1798F82C9B49DB14A6D823874785165BAAC8DB475533C9F441C';old='A69591E833088B917974D34C0C96EBE13E71B7F90402EEC81A12281F0269B21A'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='1CBC86CC847DAA619C71B8B7C8285D639FF4137202BDCF856059A4F415EFF50A';old='CFABF9AB1CAC296BE325434C6DB7BCB2F9CFEE1556729501C9A8639E8BC5860D'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='D1F59DD300D1B72C509FCB44F845DC30609D0800E2D9F87736E6E7F4C0B4C97B';old='9FAD18676BE9F55754D6E1D08220735E74D0565B4BEC27D4A8322835AC5D9FC1'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='ECB172F19020FAFDEC8321EE3666AD1A1C21EB5E3D1B2C0F98ACC4A8D711E717';old='AC7E242C28F146BA83874CB1CCD93DD146C30CABCE425BF7FEEBBAE7AABB3179'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='6AC986A567C7E0BB6A01F7A3DCA9FCEB53E49A2651FC5F2073CE11003B8EB8FD';old=$null}
)
foreach($e in $entries){$staged="target\stage-04\release\source-data\$($e.file)";$dst="target\release\source-data\$($e.file)";if((Get-FileHash $staged).Hash -ne $e.hash){throw "Candidate file mismatch $($e.file)"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Canonical old metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected canonical metadata $dst"}}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-157dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory "$rollback\source-data"|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
foreach($e in $entries){if($e.old){$dst="$rollback\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\release\source-data\$($e.file)" -Destination $dst}}
$record=[ordered]@{checkpoint='15.7-dev';verifiedExeSha256=$new;nativeTests=198;originalFallenOakDirectRuns=336;originalFallenOakWrites=2457;originalDecoratorProfiles=510;originalLightPairs=1560600;sourceVineStates=32;sourceMushroomStates=2;sourceVineSupportCases=1344;sourceVineInheritanceCases=1024;sourceMushroomSupportCases=384;sourceVinePlacementContexts=2640;sourceDecoratorToolLootRows=68;runtimeProof=$actual;limitations=@('Direct source fallen oak feature with actual vine/mushroom blocks; natural tree selector not enabled yet.','Random spreading, climbing and giant mushroom bonemeal features are deferred; current source models, state shapes, placement, support updates, loot and save/reopen are verified.')}
$contract|Add-Member -NotePropertyName sourceFallenOak -NotePropertyValue $record
try{foreach($e in $entries){$dst="target\release\source-data\$($e.file)";Copy-Item -LiteralPath "target\stage-04\release\source-data\$($e.file)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Installed metadata mismatch $dst"}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;foreach($e in $entries){if($e.old){Copy-Item -LiteralPath "$rollback\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force}else{$p="target\release\source-data\$($e.file)";if(Test-Path $p){if((Get-FileHash $p).Hash -eq $e.hash){Remove-Item -LiteralPath $p}}}};throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '15.7-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"