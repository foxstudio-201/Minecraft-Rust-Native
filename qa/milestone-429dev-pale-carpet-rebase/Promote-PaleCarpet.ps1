param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Permanent stale promotion hold missing'}
$q='qa\milestone-429dev-pale-carpet-rebase'
$focus='qa\milestone-429dev-pale-carpet-rebase-focused'
$light='qa\milestone-429dev-pale-carpet-rebase-light-focused'
$extended='qa\milestone-429dev-pale-carpet-rebase-extended-moody'
$exe='target\release\xyocraft2641.exe';$candidate='target\pale-carpet-rebase-private\release\xyocraft2641.exe'
$new=(Get-FileHash $candidate).Hash;if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'pale-carpet','light','extended'){if((gc "$q\private-rebase-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-rebase-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
$full=gc "$q\private-rebase-full.log" -Raw
if((gc "$q\private-rebase-full-exit.txt" -Raw).Trim() -ne '0' -or $full -notmatch '287 passed; 0 failed' -or $full -notmatch 'source_shears_canonical_profiles8_actual20_exact_drops16_random_class4_wear20=true' -or $full -notmatch 'source_player_gate_actual_client28_deterministic_drops10_random_loot_class18_wear28_exact=true'){throw 'Missing exact shears and inherited gate full regression'}
if((gc "$focus\pale-carpet-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Missing actual camera proof'}
$actual=gc "$focus\native-pale-carpet-proof.txt" -Raw
foreach($v in 'normal_source_world=true','diagnostic_platform=true','original_java_placement_cases_mask_0_1_9_seed0_y111=true','original_base_top_and_rng_exact=true','actual_survival_click_three_inventory_2_to_1=true','collision_bottom_1_over_16_top_none=true','save_reopen_exact=true','support_mining_ticks=24','double_height_cleanup_single_item_drop=true','mask9_north_west_lower_upper_inward_rays_exact=true','supplementary_same_camera_reopen=true','natural_and_bonemeal_deferred=true','states=[(-6076, 103207, 0), (-6072, 103225, 103297), (-6068, 103227, 103298)]'){if($actual -notmatch ([regex]::Escape($v))){throw "Missing actual $v"}}
foreach($n in 'native-pale-carpet-before.bmp','native-pale-carpet-reopened.bmp','native-pale-carpet-support-mined.bmp','native-pale-carpet-mask9-both-faces.bmp','native-pale-carpet-mask9-both-faces-reopened.bmp'){if(!(Test-Path "$focus\$n")){throw "Missing actual $n"}}
foreach($m in 'source_crack_geometry_states222_quads2288_vertices9152_original_face_uv_exact=true','source_grass_fern_model_offsets1200_fixed_selection_empty_collision_exact=true','source_single_flower_placement=640 raw_cleanup=16 loot=32 bone_meal=0 survival_break=8 registry_states=15 items=12','source_moss_blocks=2 sturdy_faces=12 supported_tool_loot_rows=10 higher_tier_hoe_rows_deferred=4 full_cube=true original_plant_support=true actual_right_click_mining_and_save_reopen=true','source_moss_vegetation_placement_cases=180 actual_support_loss_rows=3 dynamic_clicked_replace_position=true','source_moss_vegetation_blocks=3 exact_aabb_components=11 source_support_cases=45 source_sturdy_faces=18 supported_tool_loot=15 deferred_higher_hoes=6','source_moss_vegetation_model=moss_carpet actual_quads=6 original_item_model=true','source_moss_vegetation_model=azalea actual_quads=14 original_item_model=true','source_moss_vegetation_model=flowering_azalea actual_quads=14 original_item_model=true','source_pale_carpet_models=162 actual_source_quads=1364 source_textures=3 original_item_model=true','source_pale_moss_carpet_states=162 source_shape_occupancy_cells=1327104 source_updated_state_cases=129600 exact_registry_and_geometry=true','source_pale_carpet_topper_cases=24576 exact_random_boolean_calls=16384 no_unnecessary_overwrite=true','source_pale_carpet_actual_placement=2048 exact_rng_and_state=true source_support_drop_rows=4 vertical_limit_and_save_reopen_exact=true','source_single_flower_actual_right_click=true save_reopen=true creative_no_drop=true','source_creative_actual_click_all_catalog_ids=162 boundary_empty_slot_rejected=true all_four_ores_same_visible_page=11','source_flower_noise_placed_runs=640 successes=580 exact_changed_cells=19352 exact_rng=true source_stage9_index=23 unique_source_flower_states=10','source_v30_noise_flower_new_cells=63 v29_border_preserved_cells=196608 natural_oxeye_support_drop_once=true source_queue_nest_payload_save_reopen=true wrong_v29_marker_rejected=true'){if($full -notmatch ([regex]::Escape($m))){throw "Missing source inherited/full marker $m"}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Light source proof missing'}
if(@(Get-ChildItem $extended -Filter '*.bmp' -File).Count -ne 127){throw 'Extended count missing'}
if(@(Get-Content "$q\pale-carpet-lossless-exports\rgb-proof.tsv").Count -ne 28){throw 'Lossless export proof missing'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '17.9-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Missing independent approval'}
$old='8F1C24FE1735533E33220BCB2DD3DB84E5E5C00D333BC76EC3B7ED0B34C90F87';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceMossVegetationRuntime.checkpoint -ne '17.8-dev' -or $contract.sourceMossVegetationRuntime.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected predecessor'}
if($contract.PSObject.Properties.Name -contains 'sourcePaleMossCarpetRuntime'){throw 'Already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
$manifest=gc "$q\source-fixture-rebase.json" -Raw|ConvertFrom-Json
$entries=@($manifest.candidateMetadata|%{[pscustomobject]@{file=$_.file;hash=$_.sha256}})
$sd='target\pale-carpet-rebase-private\release\source-data';if($entries.Count -ne 8){throw 'Unexpected source profile manifest count'}
foreach($e in $entries){if((Get-FileHash -LiteralPath (Join-Path $sd $e.file)).Hash -ne $e.hash -or !(Test-Path -LiteralPath (Join-Path 'target\release\source-data' $e.file))){throw "Source profile invalid $($e.file)"}}
$delta=Compare-Object (FileManifest 'target\release\source-data') (FileManifest $sd)
$actualNames=@($delta|%{($_.InputObject -split '\|')[0]}|Sort-Object -Unique)
if(@($delta).Count -ne 16 -or (Compare-Object $actualNames @($entries.file|Sort-Object -Unique))){throw 'Unexpected metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-179-pale-carpet';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='17.9-dev';verifiedExeSha256=$new;nativeTests=287;sourcePaleMossCarpetStates=162;sourceModelQuads=1364;sourceShapeCells=1327104;sourceStateUpdates=129600;sourceTopperCases=24576;sourceRandomBooleanCalls=16384;sourcePlacementCases=2048;sourceSupportLossRows=4;sourceIceProfiles=815;sourceRuntimeLightProfiles=807;runtimeProof=$actual;limitations=@('Normal source diagnostic platform, original pale moss carpet states/side/topper placement and support removal. Natural and bone meal generation, full vanilla parity deferred.')}
$contract|Add-Member -NotePropertyName sourcePaleMossCarpetRuntime -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\native-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
Copy-Item -LiteralPath 'target\release\source-data' -Destination "$rb\source-data" -Recurse;$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};foreach($e in $entries){Copy-Item -LiteralPath "target\pale-carpet-rebase-private\release\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force;if((Get-FileHash "target\release\source-data\$($e.file)").Hash -ne $e.hash){throw 'Metadata install mismatch'}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}
catch{foreach($e in $entries){Copy-Item -LiteralPath "$rb\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force};if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '17.9-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"










