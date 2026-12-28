$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-161dev-fancy-oak-reference';$focus='qa\milestone-156dev-fancy-oak-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceOakLeafLifecycle.verifiedExeSha256
if($contract.sourceOakLeafLifecycle.checkpoint -ne '15.5-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '193 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\fancy-oak-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual fancy oak QA missing'}
$actual=Get-Content "$focus\native-fancy-oak-proof.txt" -Raw;foreach($v in 'normal_source_world=true','diagnostic_platform=true','direct_source_fancy_oak_feature=true','natural_selector_not_enabled=true','save_reopen_exact=true'){if($actual -notmatch $v){throw "Missing $v"}}
$dual=Get-Content "$q\private-dual-leaf-stdout.log" -Raw;if($dual -notmatch 'source_dual_leaf_path_snapshots=28 exact_scheduler_events=21'){throw 'Dual leaf source proof missing'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-156dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='15.6-dev';verifiedExeSha256=$new;nativeTests=193;originalFancyOakDirectRuns=336;originalFancyOakDirectWrites=40793;dualLeafSourceSnapshots=28;dualLeafSourceEvents=21;runtimeProof=$actual;limitations=@('Original direct fancy oak feature; full natural tree selectors, beehive, fallen trees and other species remain ongoing.','The leaf update order is source-verified; no change to old generator markers.')}
$contract|Add-Member -NotePropertyName sourceFancyOak -NotePropertyValue $record
try{Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '15.6-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"