$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$ref='qa\milestone-134dev-ice-decoration-reference';$focus='qa\milestone-131dev-ice-decoration-focused'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$old='A77EEEB0B3EAC53D10B1993FED8662BA41F58464C3830A9490C1A6711864AB06';$new=(Get-FileHash $candidate).Hash
if((Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$ref\regression-final-stdout.log" -Raw;if($log -notmatch '118 passed; 0 failed' -or $log -notmatch $new){throw 'Native test/candidate evidence missing'}
if((Get-Content "$focus\ice-decor-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual ice QA missing'}
$actual=Get-Content "$focus\native-source-ice-decor-proof.txt" -Raw
foreach($pattern in 'snow_generated_pos=','crystal_generated_pos=','target_unedited=true','save_reopen=true','exact_outline_collision=true','crystal_mined_actual_controller=true','source_drop_item=true'){if($actual -notmatch $pattern){throw "Missing $pattern"}}
$source=Get-Content "$ref\native-private-strict.log" -Raw
$tool=Get-Content "$ref\native-existing-tools-test3.log" -Raw
if($source -notmatch 'source_ice_decor_shape_states=20 outline_and_collision_exact=true' -or $source -notmatch '2 passed; 0 failed' -or $tool -notmatch 'source_ice_existing_tool_cases=100 hardness_states=20 actual_controller_cases=3 wet_crystal_preserves_water=true' -or $tool -notmatch 'source_flat_mismatches=0'){throw 'Source fixture evidence missing'}
$counts=[regex]::Matches($source,'stage6_rng=(\d+) changed_cells=(\d+)');$r=0;$c=0;foreach($x in $counts){$r+=[int]$x.Groups[1].Value;$c+=[int]$x.Groups[2].Value}
if($counts.Count -ne 6 -or $r -ne 3600 -or $c -ne 55798){throw 'Unexpected state fixture ranges'}
$files=@(
@('light-2641\states.tsv','36337765F8447159F9468B3DB6720A67B8198657070D48B2273866648C9324CE'),
@('light-2641\ao-states.tsv','3D3ADD1B15F43FD49EBA175D544225641E44F6FB93D31D53D078F450453617D5'),
@('weather-2641\source-weather-height-states.tsv','4A338FAB55619800B6940A2F73276DA22C541790A0BBA18B3178D06C6F006A61'),
@('ice-decor-2641\source-ice-decor-shapes.tsv','FB37699A5AADAD3A1688A4BF7C481F64663133FE8CA50C7170B7C1C48C2E9F81'))
$stageDir='target\stage-04\release';$oldDir='target\release'
foreach($f in $files){if((Get-FileHash "$stageDir\source-data\$($f[0])").Hash -ne $f[1]){throw 'Staged source map mismatch'}}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-131dev';if(Test-Path $rollback){throw 'Rollback exists'}
New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$present=@{};foreach($f in $files){$rel=$f[0];$path="$oldDir\source-data\$rel";$bak="$rollback\source-data\$rel";$present[$rel]=(Test-Path $path);if($present[$rel]){New-Item -ItemType Directory (Split-Path $bak) -Force|Out-Null;Copy-Item -LiteralPath $path -Destination $bak}}
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
$record=[ordered]@{checkpoint='13.1-dev';verifiedExeSha256=$new;nativeTests=118;sourceRegions=3;sourceRegionOrderCases=6;sourceStage6RngChecks=$r;sourceChangedCells=$c;sourceStage7RngChecks=144;sourcePositiveCalls=32;sourceStage8ScheduleCalls=6;sourceSnowCrystalStates=20;sourceBlockProfiles=321;sourceDirectionalPairs=618246;sourceExistingToolCases=100;sourceActualControllerCases=3;sourceFlatItemEdges=32;generator='overworld_source_ice_decor_v15';previousGeneratorPreserved='overworld_source_springs_v14';runtimeProof=$actual;limitations=@('Shovels, snowball, snow layer item and crystal placement pending.','Not all decoration structures, entities, UI, vanilla render, mod or shaderpack features implemented.')}
$contract|Add-Member -NotePropertyName sourceIceDecoration -NotePropertyValue $record
try{
foreach($f in $files){$p="$oldDir\source-data\$($f[0])";New-Item -ItemType Directory (Split-Path $p) -Force|Out-Null;Copy-Item -LiteralPath "$stageDir\source-data\$($f[0])" -Destination $p -Force;if((Get-FileHash $p).Hash -ne $f[1]){throw 'Installed data mismatch'}}
Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'}
$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8
}catch{
Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force
Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force
foreach($f in $files){$rel=$f[0];$p="$oldDir\source-data\$rel";if($present[$rel]){Copy-Item -LiteralPath "$rollback\source-data\$rel" -Destination $p -Force}else{if(Test-Path -LiteralPath $p){Remove-Item -LiteralPath $p}}};throw
}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '13.1-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git snapshot failed'}
"CANONICAL $new"
