$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$ref='qa\milestone-132dev-underground-mining-reference';$focus='qa\milestone-129dev-underground-mining-focused';$full='qa\milestone-129dev-underground-mining-live-final'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$old='141562AFB244CA90A616EBDA74EEDA61F94B65C32E4EDB02ACEB5B7E4B6B6EA1';$new=(Get-FileHash $candidate).Hash
if((Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$ref\regression-final-stdout.log" -Raw;if($log -notmatch '111 passed; 0 failed' -or $log -notmatch $new){throw 'Native test or SHA missing'}
if((Get-Content "$focus\underground-mining-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Focused native proof missing'}
$actual=Get-Content "$focus\native-underground-mining-proof.txt" -Raw;$source=Get-Content "$ref\native-mining-test.log" -Raw
foreach($k in 'emerald','clay','magma'){if($actual -notmatch "$($k)_generated_target=.*source_before=true mined_drop_item=\d+ count=\d+ save_reopen=true pickup=true"){throw "Actual $k proof missing"}}
if($source -notmatch 'source_underground_mining_profiles=4 tool_eligibility=16 loot_cases=3072 block_item_seeds=4 actual_controller_cases=6 drop_save_reopen=true' -or $source -notmatch '1 passed; 0 failed'){throw 'Source test missing'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical game still running'}}catch{if($_ -match 'Canonical game still running'){throw}}}
$rollback='qa\rollback-129dev';if(Test-Path $rollback){throw 'Rollback exists'}
New-Item -ItemType Directory -Path $rollback|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
$record=[ordered]@{checkpoint='12.9-dev';verifiedExeSha256=$new;nativeTests=111;sourceMiningProfiles=4;sourceToolEligibility=16;sourceLootCases=3072;sourceItemSeeds=4;sourceFlatItems=2;sourceFlatEdges=60;sourceFlatQuads=64;sourceFlatClusterOffsets=8;actualNativeMiningControllerCases=6;clayRecipeActualConsumption=$true;sourceGeneratedWorldProof=$actual;notComplete=@('Magma hot-floor/bubbles, fortune, silk touch and non-supported tools/items remain incomplete.','Full vanilla gameplay/worldgen, entities and visuals not complete.')}
$contract|Add-Member -NotePropertyName sourceUndergroundMining -NotePropertyValue $record
try { Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'} } catch { Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;throw }
$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '12.9-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git snapshot failed'}
"CANONICAL $new"

