$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-141dev-lichen-stage9';$focus='qa\milestone-137dev-lichen-stage9-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceGlowLichenGameplay.verifiedExeSha256
if($contract.sourceGlowLichenGameplay.checkpoint -ne '13.6-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '137 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\lichen-stage9-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual stage9 QA missing'}
$actual=Get-Content "$focus\native-stage9-lichen-proof.txt" -Raw;foreach($v in 'normal_source_world=true','generator_v16=true','no_manual_edits=true','source_generated_lichen_count=','save_reopen_exact=true'){if($actual -notmatch $v){throw "Missing $v"}}
$private=Get-Content "$q\private-stage-v16-tests-stdout.log" -Raw
if($private -notmatch 'old_v15_cells=196608 old_border_save_preserved=true fresh_v16_natural_lichen=7 v16_reopen_exact=true' -or $private -notmatch 'source_lichen_region=ocean order=reverse traces=12 native_lichen=1'){throw 'Source v16 exact migration proof missing'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-137dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='13.7-dev';verifiedExeSha256=$new;nativeTests=137;generator='overworld_source_lichen_v16';sourceStage=9;sourceIndex=2;regions=2;orders=2;sourceRngTraces=48;lushLichen=7;oceanLichen=1;priorCellRegression=$true;oldV15Cells=196608;oldBorderPreserved=$true;v16ReopenExact=$true;runtimeProof=$actual;limitations=@('Dripstone block is the one unimplemented original eligible host; no substitution.','Other source stage9 features and complete biome/worldgen not yet implemented.','Source water and bone meal interactions separate upcoming checkpoint.')}
$contract|Add-Member -NotePropertyName sourceNaturalGlowLichen -NotePropertyValue $record
try{Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '13.7-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"
