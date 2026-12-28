$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$ref='qa\milestone-133dev-springs-reference';$focus='qa\milestone-130dev-springs-focused'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$old='F209AC1B7ED6EAEF0CB26A45B1CC7458FF581EE85EF4017A2FC730697272810D';$new=(Get-FileHash $candidate).Hash
if((Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$ref\regression-final-stdout.log" -Raw;if($log -notmatch '114 passed; 0 failed' -or $log -notmatch $new){throw 'Native tests or candidate SHA missing'}
if((Get-Content "$focus\spring-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual source spring QA missing'}
$actual=Get-Content "$focus\native-source-spring-proof.txt" -Raw;if($actual -notmatch 'source_spring_two_actual_events=true scheduled_delay=0 reopened_due_unchanged=true'){throw 'Source schedule execution missing'}
foreach($k in 'water','lava'){if($actual -notmatch "$($k)_generated_source=.*source_target_unedited=true"){throw "Actual spring $k proof missing"}}
$source=Get-Content "$ref\native-spring-test.log" -Raw
if($source -notmatch 'source_spring_synthetic_cases=\[240, 240, 240\] positive=\[56, 32, 24\]' -or $source -notmatch '2 passed; 0 failed'){throw 'Source spring test missing'}
$m=[regex]::Matches($source,'stage6_rng=(\d+) changed_cells=(\d+)');$r=0;$c=0;foreach($x in $m){$r+=[int]$x.Groups[1].Value;$c+=[int]$x.Groups[2].Value}
$m2=[regex]::Matches($source,'source_springs_rng=(\d+) exact_ticks=(\d+)');$sr=0;$t=0;foreach($x in $m2){$sr+=[int]$x.Groups[1].Value;$t+=[int]$x.Groups[2].Value}
if($m.Count -ne 12 -or $r -ne 4842 -or $c -ne 153169 -or $sr -ne 336 -or $t -ne 38){throw 'Source fixture counts mismatch'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical still running'}}catch{if($_ -match 'Canonical still running'){throw}}}
$rollback='qa\rollback-130dev';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
$rec=[ordered]@{checkpoint='13.0-dev';verifiedExeSha256=$new;nativeTests=114;sourceReferenceRegions=6;sourceRegionOrderCases=12;sourceStage6RngChecks=$r;sourceChangedCells=$c;sourceStage8RngChecks=$sr;sourceScheduleCalls=$t;sourceSyntheticCases=720;sourceSyntheticPositive=@(56,32,24);sourceHeightmapNestedTags=76;sourceHeightmapNames=1024;generator='overworld_source_springs_v14';preservedV13SaveBorderCells=98304;fluidSpringScheduleDelay=0;runtimeProof=$actual;limitations=@('No claim all stage7/9/10, structures, mobs, complete GUI, rendering or mod/shaderpack parity.','Frozen lava synthetic positive and region RNG verified; no naturally placed frozen lava source in tested regions.')}
$contract|Add-Member -NotePropertyName sourceSpringGeneration -NotePropertyValue $rec
try{Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'}}catch{Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;throw}
$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '13.0-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"

