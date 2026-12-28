# Hold canonical promotions while user-reported leaf visual issue is under source audit.
$leafVisualHold='D:\dev\26.4.1 Rust\qa\leaf-visual-audit-hold.json'
while(Test-Path -LiteralPath $leafVisualHold){Start-Sleep -Seconds 15}
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-168dev-birch-sapling-reference';$focus='qa\milestone-163dev-birch-sapling-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
& pwsh -NoProfile -File 'D:\dev\26.4.1 Rust\tools\visual-qa\Assert-ReviewedCheckpoint.ps1' -Checkpoint '16.3-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw "Visual/content gate not approved"}

$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceBirchTreeFeature.verifiedExeSha256
if($contract.sourceBirchTreeFeature.checkpoint -ne '16.2-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '227 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\birch-sapling-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual fallen oak QA missing'}
$actual=Get-Content "$focus\native-birch-sapling-proof.txt" -Raw;foreach($v in "normal_source_world=true","source_birch_bonemeal_actual_right_click=true","seed=190","item_consumed=1","source_flower_hive=true","original_occupant_timers=396_78","hive_height=114","exact_rng=true","exact_leaf_queue=true","save_reopen_exact=true"){if($actual -notmatch $v){throw "Missing $v"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='3F9E878ED2A0718F4A82CE30B29E18498C5828FD10D1EB6C3D9B2AAA380B4A7F';old='3F9E878ED2A0718F4A82CE30B29E18498C5828FD10D1EB6C3D9B2AAA380B4A7F'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='8D0C2DBEE304F077ADD594DEDCC0E1381AD62D5BC30DAB40CAA025C11428090A';old='8D0C2DBEE304F077ADD594DEDCC0E1381AD62D5BC30DAB40CAA025C11428090A'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='8208BA0FD34B4382441BE0565C12AE72CD780D5D5B25755F19E69F3BEDC69B82';old='8208BA0FD34B4382441BE0565C12AE72CD780D5D5B25755F19E69F3BEDC69B82'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='19EACC54C18EB585B74F9A28FAE2B5AC63A392D64629841860F33B7561A71D0B';old='19EACC54C18EB585B74F9A28FAE2B5AC63A392D64629841860F33B7561A71D0B'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='2C459905BDEBA75FF3BBA388392611208FA1DB2A83CFB66EF61B4D41C2804938';old='2C459905BDEBA75FF3BBA388392611208FA1DB2A83CFB66EF61B4D41C2804938'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='A0E66B16FF232FB7B05B79D455430481FE1C3631934B67B8A23873518F048E83';old='A0E66B16FF232FB7B05B79D455430481FE1C3631934B67B8A23873518F048E83'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='3C7A801587F3E4E10409BE94E8B8E3861617BE91E6A10F2EE5EA8DCB04122EFE';old='3C7A801587F3E4E10409BE94E8B8E3861617BE91E6A10F2EE5EA8DCB04122EFE'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='A38B5CC9CD7C29276B35CC47074E3B1416B3797CA95781E9C91E3DABBF42D5D0';old='A38B5CC9CD7C29276B35CC47074E3B1416B3797CA95781E9C91E3DABBF42D5D0'}
)
foreach($e in $entries){$staged="target\stage-04\release\source-data\$($e.file)";$dst="target\release\source-data\$($e.file)";if((Get-FileHash $staged).Hash -ne $e.hash){throw "Candidate file mismatch $($e.file)"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Canonical old metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected canonical metadata $dst"}}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-163dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory "$rollback\source-data"|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
foreach($e in $entries){if($e.old){$dst="$rollback\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\release\source-data\$($e.file)" -Destination $dst}}
$record=[ordered]@{checkpoint='16.3-dev';verifiedExeSha256=$new;nativeTests=227;sourceBirchSaplingSelectorCases=4096;sourceGrowthCases=640;sourceGrowthChanges=16266;sourceBoneMealCases=768;sourceBoneMealAccepted=640;sourceBoneMealChanges=5270;sourceRandomLightCases=512;sourceRetryAttempts=19;sourceMinimumHeight=5;sourceSupportProfiles=592;runtimeProof=$actual;limitations=@('Original birch sapling two stages, placement/support, bone meal, retry, source night/block-light random tick verified. Natural birch forest worldgen separate.','Other sapling species and bee entity AI/honey incomplete. No user Java world or launcher change.')}
$contract|Add-Member -NotePropertyName sourceBirchSaplingGrowth -NotePropertyValue $record
try{foreach($e in $entries){$dst="target\release\source-data\$($e.file)";Copy-Item -LiteralPath "target\stage-04\release\source-data\$($e.file)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Installed metadata mismatch $dst"}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;foreach($e in $entries){if($e.old){Copy-Item -LiteralPath "$rollback\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force}else{$p="target\release\source-data\$($e.file)";if(Test-Path $p){if((Get-FileHash $p).Hash -eq $e.hash){Remove-Item -LiteralPath $p}}}};throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '16.3-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"


