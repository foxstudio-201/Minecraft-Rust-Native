param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Permanent stale promotion hold missing'}
$q='qa\milestone-180dev-forest-flower-worldgen-reference'
$focus='qa\milestone-180dev-forest-flowers-worldgen-catalog-fixed-focused'
$light='qa\milestone-180dev-forest-flowers-worldgen-catalog-fixed-light-focused'
$extended='qa\milestone-180dev-forest-flowers-worldgen-catalog-fixed-extended-moody'
$exe='target\release\xyocraft2641.exe';$candidate='target\forest-flower-worldgen-catalog-fixed-private\release\xyocraft2641.exe'
$new=(Get-FileHash $candidate).Hash;if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'forest-flowers-worldgen','light','extended'){if((gc "$q\private-catalog-fixed-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-catalog-fixed-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
$full=gc "$q\private-catalog-fixed-full.log" -Raw
if((gc "$q\private-catalog-fixed-full-exit.txt" -Raw).Trim() -ne '0' -or $full -notmatch '268 passed; 0 failed' -or $full -notmatch 'source_creative_actual_click_all_catalog_ids=148 boundary_empty_slot_rejected=true all_four_ores_same_visible_page=11' -or $full -notmatch 'source_forest_flower_placement=288 raw_cleanup=11 loot=28 bone_meal=6 survival_break=7 registry_states=7 items=4' -or $full -notmatch 'source_forest_flower_actual_right_click=true vertical_section_seam=true save_reopen=true'){throw 'Missing exact full regression/source migration'}
if((gc "$focus\forest-flowers-worldgen-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Missing actual camera proof'}
$actual=gc "$focus\native-forest-flowers-worldgen-proof.txt" -Raw
foreach($v in 'normal_source_world=true','diagnostic_platform=false','natural_stage9_index=21','source_seed=2641','source_lilac_pair=(17776,64,9523)','source_sampled_flower_halves=56','queue_payload_and_flower_save_reopen_exact=true','old_v28_generator_separate=true'){if($actual -notmatch ([regex]::Escape($v))){throw "Missing actual $v"}}
foreach($n in 'native-forest-flowers-forest.bmp','native-forest-flowers-pair.bmp','native-forest-flowers-pair-reopened.bmp'){if(!(Test-Path "$focus\$n")){throw "Missing actual $n"}}
if($full -notmatch 'source_forest_flowers_original_placed_runs=640 successes=50 exact_changed_cells=2616 exact_rng=true source_stage9_index=21' -or $full -notmatch 'forest_flowers_native_stage9_origin_traces=132 exact_combined_changed_cells=102506 tree_cells=5281 flower_cells=64' -or $full -notmatch 'source_v29_flower_new_cells=32 v28_border_preserved_cells=196608 natural_pair_and_support_drop_once=true original_queue_and_nest_payload_save_reopen=true old_generator_marker_preserved=true'){throw 'Missing source stage9 or generator migration proof'}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Light source proof missing'}
if(@(Get-ChildItem $extended -Filter '*.bmp' -File).Count -ne 127){throw 'Extended count missing'}
if(@(Get-Content "$q\catalog-fixed-lossless-exports\rgb-proof.tsv").Count -ne 25){throw 'Lossless export proof missing'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '17.4-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Missing independent approval'}
$old='6A4A02C1BF8B35739C49DCE7F887610F29D091EFA5E45F6A0BCA790DE33AE649';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceForestFlowerRuntime.checkpoint -ne '17.3-dev' -or $contract.sourceForestFlowerRuntime.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected predecessor'}
if($contract.PSObject.Properties.Name -contains 'sourceForestFlowerNaturalWorldgen'){throw 'Already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
$entries=@()
$delta=Compare-Object (FileManifest 'target\release\source-data') (FileManifest 'target\forest-flower-worldgen-catalog-fixed-private\release\source-data');if(@($delta).Count -ne 0){throw 'Unexpected metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-174-forest-flower-worldgen-final';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='17.4-dev';verifiedExeSha256=$new;nativeTests=268;generator='overworld source v29';sourceStage9Index=21;sourcePlacedRuns=640;sourceSuccessfulPlaced=50;sourcePlacedStateCells=2616;sourceCombinedCells=102506;sourceFlowerCells=64;runtimeProof=$actual;limitations=@('Natural tall flowers/lily in Flower Forest configured feature; other flower selectors and full Vanilla worldgen remain separate pending scopes.')}
$contract|Add-Member -NotePropertyName sourceForestFlowerNaturalWorldgen -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\visual-catalog-fixed-final-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
Copy-Item -LiteralPath 'target\release\source-data' -Destination "$rb\source-data" -Recurse;$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};foreach($e in $entries){Copy-Item -LiteralPath "target\forest-flower-worldgen-catalog-fixed-private\release\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force;if((Get-FileHash "target\release\source-data\$($e.file)").Hash -ne $e.hash){throw 'Metadata install mismatch'}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}
catch{foreach($e in $entries){Copy-Item -LiteralPath "$rb\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force};if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '17.4-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"


