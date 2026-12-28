$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-158dev-fern-reference';$focus='qa\milestone-153dev-fern-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceTallGrassGeneration.verifiedExeSha256
if($contract.sourceTallGrassGeneration.checkpoint -ne '15.2-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '182 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\fern-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual lichen QA missing'}
$actual=Get-Content "$focus\native-fern-proof.txt" -Raw;foreach($v in 'normal_source_world=true','source_fern_and_large_fern=true','vertical_seam=111_112','blocked_upper_no_half=true','actual_right_click_both_items=true','save_reopen_exact=true','large_fern_shears_yield=2','small_fern_shears_yield=1','shears_damage_total=2'){if($actual -notmatch $v){throw "Missing $v"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='29080B6A42906A4C063CDA77AF03363AD2A8A3A0C7F95C6FA0A2024EB90DD63E';old='10C52AFAFB07B77EF3D9694F4D1EAEF96E104B4A7471278065436D2CA63F6A37'}
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='FB11A8D3E71472386D8087C657264EC15B5695AA7F5A50EAE41A23535BF0080A';old='D8B0EC6039167FB4D5D7C8DC61072E380F85B42E1141293E66631CC0DCEEFCAA'}
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='CA3AE560C6F45E1F08D9A41AB9C17DA4BC0CEF50B6362B639FED2556C9AB98E3';old='9CD392A67C62A7FC2A9D5C1572D7787D7F333B563A42C0EF8A5B25D1624E30AD'}
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='A69591E833088B917974D34C0C96EBE13E71B7F90402EEC81A12281F0269B21A';old='A9A01DCE82D420C5FC3AB55415240208AAE02B49D77846F9123C17545F0153ED'}
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='CFABF9AB1CAC296BE325434C6DB7BCB2F9CFEE1556729501C9A8639E8BC5860D';old='E237EBFDA0813BD233AD8993A0E0E625932E291A6A4210ADB0655697143BD3A7'}
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='9FAD18676BE9F55754D6E1D08220735E74D0565B4BEC27D4A8322835AC5D9FC1';old='25990DCFFB09241DE3C15F013D5C5CAB898B042EFB7DB6EE1830DFECB80E9748'}
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='AC7E242C28F146BA83874CB1CCD93DD146C30CABCE425BF7FEEBBAE7AABB3179';old='E2EA2D52CB82BFE17860211F6E648DFF9EB4824DB5DD7A1308932CB5DC053AAD'}
)
foreach($e in $entries){$staged="target\stage-04\release\source-data\$($e.file)";$dst="target\release\source-data\$($e.file)";if((Get-FileHash $staged).Hash -ne $e.hash){throw "Candidate file mismatch $($e.file)"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Canonical old metadata mismatch $dst"}}else{if(Test-Path $dst){throw "Unexpected existing metadata $dst"}}}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-153dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory "$rollback\source-data"|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
foreach($e in $entries){if($e.old){$dst="$rollback\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\release\source-data\$($e.file)" -Destination $dst}}
$record=[ordered]@{checkpoint='15.3-dev';verifiedExeSha256=$new;nativeTests=182;sourceFernPlacementCases=9;sourceLargeFernPlacementCases=18;unsupportedSubstrateCases=3;sourceFernLootRows=1536;sourceLargeFernLootRows=6144;sourceSupportRemovalRows=512;sourceFernSupportSeeds=19;sourceLargeFernSupportSeeds=15;sourceProfiles=476;sourceLightPairs=1359456;verticalSeam='111/112';runtimeProof=$actual;limitations=@('Fern and large fern exact direct placement and shears/drop lifecycle verified. Natural fern-bearing stage9 generation remains for next checkpoint.','Three placement cases use unsupported original substrate, no fabricated mapping.')}
$contract|Add-Member -NotePropertyName sourceFernLifecycle -NotePropertyValue $record
try{
 foreach($e in $entries){$dst="target\release\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\stage-04\release\source-data\$($e.file)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Installed metadata mismatch $dst"}}
 Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8
}catch{
 Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force
 foreach($e in $entries){if($e.old){Copy-Item -LiteralPath "$rollback\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force}};throw
}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '15.3-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"














