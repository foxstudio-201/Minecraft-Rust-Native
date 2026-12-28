param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Permanent stale promotion hold missing'}
$q='qa\milestone-456dev-pale-carpet-bonemeal-rebase'
$focus='qa\milestone-456dev-pale-carpet-bonemeal-rebase-focused'
$light='qa\milestone-456dev-pale-carpet-bonemeal-rebase-light-focused'
$extended='qa\milestone-456dev-pale-carpet-bonemeal-rebase-extended-moody'
$exe='target\release\xyocraft2641.exe';$candidate='target\pale-carpet-bonemeal-rebase-private\release\xyocraft2641.exe'
$new=(Get-FileHash $candidate).Hash;if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'pale-carpet-bonemeal','light','extended'){if((gc "$q\private-rebase-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-rebase-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
$full=gc "$q\private-rebase-full.log" -Raw
if((gc "$q\private-rebase-full-exit.txt" -Raw).Trim() -ne '0' -or $full -notmatch '292 passed; 0 failed' -or $full -notmatch 'source_shears_canonical_profiles8_actual20_exact_drops16_random_class4_wear20=true' -or $full -notmatch 'source_player_gate_actual_client28_deterministic_drops10_random_loot_class18_wear28_exact=true'){throw 'Missing exact shears and inherited gate full regression'}
if((gc "$focus\pale-carpet-bonemeal-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Missing actual camera proof'}
$actual=gc "$focus\native-pale-carpet-bonemeal-proof.txt" -Raw
foreach($v in 'original_source_fixture_lower_37680_to_37689_upper_37761=true','actual_right_click_item2_to1=true','repeat_rejected_rng_unchanged=true','save_reopen_exact_source_states_count_and_rng=true','actual_Normal_diagnostic_platform_not_natural_feature=true'){if($actual-notmatch ([regex]::Escape($v))){throw "Missing actual original pale carpet evidence $v"}}
if($full-notmatch 'source_pale_carpet_bonemeal_cases=2048 valid_consumptions=323 exact_final_states=true no_rng_consumed=true actual_right_click_repeat_and_save=true' -or $full-notmatch 'source_moss_bonemeal_runs=1536 ordered_source_writes=74934 exact_rng=true'){throw 'Missing exact source pale carpet or prior moss regression'}
$pre=gc "$q\native-installed-preflight-proof.json" -Raw|ConvertFrom-Json;if($pre.actualExitCode-ne 0 -or $pre.expectedTests-ne 1 -or $pre.stdoutSha256-ne (Get-FileHash "$q\native-installed-preflight.log").Hash -or (gc "$q\native-installed-preflight.log" -Raw)-notmatch 'actual_production_installed_runtime_light_local_decorator_lichen_ice_weather_profiles_exact=true states=807'){throw 'Missing bound actual installed profile proof'}
foreach($image in 'before','grown','reopened','elevated'){if(!(Test-Path "$focus\native-pale-carpet-bonemeal-$image.bmp")){throw "Missing actual $image"}}
foreach($m in 'source_crack_geometry_states222_quads2288_vertices9152_original_face_uv_exact=true','source_grass_fern_model_offsets1200_fixed_selection_empty_collision_exact=true','source_single_flower_placement=640 raw_cleanup=16 loot=32 bone_meal=0 survival_break=8 registry_states=15 items=12','source_moss_blocks=2 sturdy_faces=12 supported_tool_loot_rows=10 higher_tier_hoe_rows_deferred=4 full_cube=true original_plant_support=true actual_right_click_mining_and_save_reopen=true','source_moss_vegetation_placement_cases=180 actual_support_loss_rows=3 dynamic_clicked_replace_position=true','source_moss_vegetation_blocks=3 exact_aabb_components=11 source_support_cases=45 source_sturdy_faces=18 supported_tool_loot=15 deferred_higher_hoes=6','source_moss_vegetation_model=moss_carpet actual_quads=6 original_item_model=true','source_moss_vegetation_model=azalea actual_quads=14 original_item_model=true','source_moss_vegetation_model=flowering_azalea actual_quads=14 original_item_model=true','source_pale_carpet_models=162 actual_source_quads=1364 source_textures=3 original_item_model=true','source_pale_moss_carpet_states=162 source_shape_occupancy_cells=1327104 source_updated_state_cases=129600 exact_registry_and_geometry=true','source_pale_carpet_topper_cases=24576 exact_random_boolean_calls=16384 no_unnecessary_overwrite=true','source_pale_carpet_actual_placement=2048 exact_rng_and_state=true source_support_drop_rows=4 vertical_limit_and_save_reopen_exact=true','source_fresh_player_modes4_original_inventory172_menu_and_equipment_empty=true native_supported37_inventory_slots_empty=true qa_sample_spawn_unchanged=true prior_saved_inventory_counts_damage_offhand_selected_exact=true equipment_and_other_modes_deferred=true','source_single_flower_actual_right_click=true save_reopen=true creative_no_drop=true','source_creative_actual_click_all_catalog_ids=162 boundary_empty_slot_rejected=true all_four_ores_same_visible_page=11','source_flower_noise_placed_runs=640 successes=580 exact_changed_cells=19352 exact_rng=true source_stage9_index=23 unique_source_flower_states=10','source_v30_noise_flower_new_cells=63 v29_border_preserved_cells=196608 natural_oxeye_support_drop_once=true source_queue_nest_payload_save_reopen=true wrong_v29_marker_rejected=true'){if($full -notmatch ([regex]::Escape($m))){throw "Missing source inherited/full marker $m"}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Light source proof missing'}
if(@(Get-ChildItem $extended -Filter '*.bmp' -File).Count -ne 127){throw 'Extended count missing'}
if(@(Get-Content "$q\pale-carpet-bonemeal-lossless-exports\rgb-proof.tsv").Count -ne 26){throw 'Lossless export proof missing'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '18.1-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Missing independent approval'}
$old='2924B6E276D2E24ECF655BB56284643DC6D65AC5D35060A7C41954DB6CB694ED';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceMossBoneMealRuntime.checkpoint-ne '18.0-dev' -or $contract.sourceMossBoneMealRuntime.verifiedExeSha256-ne $old -or (Get-FileHash $exe).Hash-ne $old){throw 'Unexpected predecessor'}
if($contract.PSObject.Properties.Name-contains 'sourcePaleCarpetBoneMealRuntime'){throw 'Already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
$manifest=gc "$q\source-fixture-rebase.json" -Raw|ConvertFrom-Json
$entries=@($manifest.candidateMetadata|%{[pscustomobject]@{file=$_.file;hash=$_.sha256}})
$sd='target\pale-carpet-bonemeal-rebase-private\release\source-data';if($entries.Count -ne 8){throw 'Unexpected source profile manifest count'}
foreach($e in $entries){if((Get-FileHash -LiteralPath (Join-Path $sd $e.file)).Hash -ne $e.hash -or !(Test-Path -LiteralPath (Join-Path 'target\release\source-data' $e.file))){throw "Source profile invalid $($e.file)"}}
$delta=Compare-Object (FileManifest 'target\release\source-data') (FileManifest $sd)
$actualNames=@($delta|%{($_.InputObject -split '\|')[0]}|Sort-Object -Unique)
if(@($delta).Count -ne 0){throw 'Unexpected metadata delta: pale carpet bone meal patch must retain every source state profile'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-181-pale-carpet-bonemeal';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='18.1-dev';verifiedExeSha256=$new;nativeTests=292;sourceBoneMealCases=2048;sourceValidConsumptions=323;runtimeProof=$actual;limitations=@('Only direct source pale moss carpet bone meal growth, rejection and persistence. Isolated Normal diagnostic fixture. Natural moss generation, all flora, full vanilla graphics and GUI parity remain separate.')}
$contract|Add-Member -NotePropertyName sourcePaleCarpetBoneMealRuntime -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\native-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
Copy-Item -LiteralPath 'target\release\source-data' -Destination "$rb\source-data" -Recurse;$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};foreach($e in $entries){Copy-Item -LiteralPath "target\pale-carpet-bonemeal-rebase-private\release\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force;if((Get-FileHash "target\release\source-data\$($e.file)").Hash -ne $e.hash){throw 'Metadata install mismatch'}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}
catch{foreach($e in $entries){Copy-Item -LiteralPath "$rb\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force};if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '18.1-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"











