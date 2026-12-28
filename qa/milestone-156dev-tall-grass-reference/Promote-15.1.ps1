$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-156dev-tall-grass-reference';$focus='qa\milestone-151dev-tall-grass-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json;$old=$contract.sourceGrassGeneration.verifiedExeSha256
if($contract.sourceGrassGeneration.checkpoint -ne '15.0-dev' -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$q\regression-final-stdout.log" -Raw;if($log -notmatch '176 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\tall-grass-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual lichen QA missing'}
$actual=Get-Content "$focus\native-tall-grass-proof.txt" -Raw;foreach($v in 'normal_source_world=true','vertical_seam=111_112','blocked_upper_no_half=true','actual_right_click_pair=true','save_reopen_both=true','source_shears_yield=2','source_shears_damage=1','both_removed=true'){if($actual -notmatch $v){throw "Missing $v"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='10C52AFAFB07B77EF3D9694F4D1EAEF96E104B4A7471278065436D2CA63F6A37';old='832E7C41E191A8BE5BC69025D2D77E729E9FB8126EDBFAC19F7EEF975A720E36'}
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='D8B0EC6039167FB4D5D7C8DC61072E380F85B42E1141293E66631CC0DCEEFCAA';old='72F81462BFB4D14EB4353D2D8FEF021317CD3782F8020C6FED931C03A0B5EB3E'}
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='9CD392A67C62A7FC2A9D5C1572D7787D7F333B563A42C0EF8A5B25D1624E30AD';old='0EDD872FAC4DD1FFA5FB72CE1A4C2DCAA1EC42E11A11B54DF6C05AA3D225E490'}
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='A9A01DCE82D420C5FC3AB55415240208AAE02B49D77846F9123C17545F0153ED';old='86E36DDA6D7B2C6DAA2ACF09CE1D196176A5B30391F4BD379A39460C62515E05'}
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='E237EBFDA0813BD233AD8993A0E0E625932E291A6A4210ADB0655697143BD3A7';old='8E58EDE90005AB3BEC3D85A1A3301F2BD70EC52F13D7954DF86FC4065656FC28'}
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='25990DCFFB09241DE3C15F013D5C5CAB898B042EFB7DB6EE1830DFECB80E9748';old='1B3AD4D4FBBFE8C258DBAC2B24740F4FD6090B850BFC7289B2828042BADDAEE8'}
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='E2EA2D52CB82BFE17860211F6E648DFF9EB4824DB5DD7A1308932CB5DC053AAD';old='C4465871C006E049A1633C49865A16D404E5760962B4E3428C7E572AAAA19072'}
)
foreach($e in $entries){$staged="target\stage-04\release\source-data\$($e.file)";$dst="target\release\source-data\$($e.file)";if((Get-FileHash $staged).Hash -ne $e.hash){throw "Candidate file mismatch $($e.file)"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Canonical old metadata mismatch $dst"}}else{if(Test-Path $dst){throw "Unexpected existing metadata $dst"}}}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-151dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory "$rollback\source-data"|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
foreach($e in $entries){if($e.old){$dst="$rollback\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\release\source-data\$($e.file)" -Destination $dst}}
$record=[ordered]@{checkpoint='15.1-dev';verifiedExeSha256=$new;nativeTests=176;sourcePlacementCases=18;unsupportedSubstrateCases=2;sourceLootRows=6144;sourceSupportRemovalRows=384;sourceSupportLossSeeds=17;sourceProfiles=473;sourceLightPairs=1342374;verticalSeam='111/112';runtimeProof=$actual;limitations=@('Tall grass paired lifecycle and direct placement verified. Natural tall grass stage9 generation remains for next checkpoint.','Two unsupported source substrate cases correspond to blocks not yet implemented; no fabricated mapping.')}
$contract|Add-Member -NotePropertyName sourceTallGrassLifecycle -NotePropertyValue $record
try{
 foreach($e in $entries){$dst="target\release\source-data\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath "target\stage-04\release\source-data\$($e.file)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Installed metadata mismatch $dst"}}
 Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8
}catch{
 Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force
 foreach($e in $entries){if($e.old){Copy-Item -LiteralPath "$rollback\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force}};throw
}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '15.1-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"













