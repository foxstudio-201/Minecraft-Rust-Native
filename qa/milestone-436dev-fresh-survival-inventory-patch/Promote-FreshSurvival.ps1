param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Permanent stale promotion hold missing'}
$q='qa\milestone-436dev-fresh-survival-inventory-patch'
$focus='qa\milestone-436dev-fresh-survival-inventory-patch-focused'
$light='qa\milestone-436dev-fresh-survival-inventory-patch-light-focused'
$extended='qa\milestone-436dev-fresh-survival-inventory-patch-extended-moody'
$exe='target\release\xyocraft2641.exe';$candidate='target\fresh-survival-inventory-private\release\xyocraft2641.exe'
$new=(Get-FileHash $candidate).Hash;if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'fresh-survival','light','extended'){if((gc "$q\private-rebase-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-rebase-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
$full=gc "$q\private-rebase-full.log" -Raw
if((gc "$q\private-rebase-full-exit.txt" -Raw).Trim() -ne '0' -or $full -notmatch '288 passed; 0 failed' -or $full -notmatch 'source_shears_canonical_profiles8_actual20_exact_drops16_random_class4_wear20=true' -or $full -notmatch 'source_player_gate_actual_client28_deterministic_drops10_random_loot_class18_wear28_exact=true'){throw 'Missing exact shears and inherited gate full regression'}
if((gc "$focus\fresh-survival-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Missing actual camera proof'}
$actual=gc "$focus\native-fresh-survival-proof.txt" -Raw
foreach($v in 'normal_source_world=true','no_diagnostic_world_edits=true','original_fresh_survival_inventory_supported37_empty=true','selected0=true','actual_hotbar_and_survival_inventory=true','save_reopen_empty_exact=true','prior_save_hotbar_backpack_counts_damage_offhand_selected_exact=true','prototype_sample_initializer_unchanged=true','bonus_chest_other_modes_armor_deferred=true'){if($actual -notmatch ([regex]::Escape($v))){throw "Missing actual $v"}}
foreach($n in 'native-fresh-survival-hotbar.bmp','native-fresh-survival-inventory.bmp','native-fresh-survival-reopened.bmp','native-existing-survival-preserved.bmp'){if(!(Test-Path "$focus\$n")){throw "Missing actual $n"}}
foreach($m in 'source_crack_geometry_states222_quads2288_vertices9152_original_face_uv_exact=true','source_grass_fern_model_offsets1200_fixed_selection_empty_collision_exact=true','source_single_flower_placement=640 raw_cleanup=16 loot=32 bone_meal=0 survival_break=8 registry_states=15 items=12','source_moss_blocks=2 sturdy_faces=12 supported_tool_loot_rows=10 higher_tier_hoe_rows_deferred=4 full_cube=true original_plant_support=true actual_right_click_mining_and_save_reopen=true','source_moss_vegetation_placement_cases=180 actual_support_loss_rows=3 dynamic_clicked_replace_position=true','source_moss_vegetation_blocks=3 exact_aabb_components=11 source_support_cases=45 source_sturdy_faces=18 supported_tool_loot=15 deferred_higher_hoes=6','source_moss_vegetation_model=moss_carpet actual_quads=6 original_item_model=true','source_moss_vegetation_model=azalea actual_quads=14 original_item_model=true','source_moss_vegetation_model=flowering_azalea actual_quads=14 original_item_model=true','source_pale_carpet_models=162 actual_source_quads=1364 source_textures=3 original_item_model=true','source_pale_moss_carpet_states=162 source_shape_occupancy_cells=1327104 source_updated_state_cases=129600 exact_registry_and_geometry=true','source_pale_carpet_topper_cases=24576 exact_random_boolean_calls=16384 no_unnecessary_overwrite=true','source_pale_carpet_actual_placement=2048 exact_rng_and_state=true source_support_drop_rows=4 vertical_limit_and_save_reopen_exact=true','source_fresh_player_modes4_original_inventory172_menu_and_equipment_empty=true native_supported37_inventory_slots_empty=true qa_sample_spawn_unchanged=true prior_saved_inventory_counts_damage_offhand_selected_exact=true equipment_and_other_modes_deferred=true','source_single_flower_actual_right_click=true save_reopen=true creative_no_drop=true','source_creative_actual_click_all_catalog_ids=162 boundary_empty_slot_rejected=true all_four_ores_same_visible_page=11','source_flower_noise_placed_runs=640 successes=580 exact_changed_cells=19352 exact_rng=true source_stage9_index=23 unique_source_flower_states=10','source_v30_noise_flower_new_cells=63 v29_border_preserved_cells=196608 natural_oxeye_support_drop_once=true source_queue_nest_payload_save_reopen=true wrong_v29_marker_rejected=true'){if($full -notmatch ([regex]::Escape($m))){throw "Missing source inherited/full marker $m"}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Light source proof missing'}
if(@(Get-ChildItem $extended -Filter '*.bmp' -File).Count -ne 127){throw 'Extended count missing'}
if(@(Get-Content "$q\fresh-survival-lossless-exports\rgb-proof.tsv").Count -ne 26){throw 'Lossless export proof missing'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '17.9.1-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Missing independent approval'}
$inherited=gc "$q\verified-pale-camera-inherited.json" -Raw|ConvertFrom-Json;if(!$inherited.inheritedCorrectedCamera -or $inherited.predecessor -ne '17.9-dev'){throw 'Missing exact corrected camera rebase'};$old=$inherited.verifiedExeSha256;$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourcePaleMossCarpetRuntime.checkpoint -ne '17.9-dev' -or $contract.sourcePaleMossCarpetRuntime.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected predecessor'}
if($contract.PSObject.Properties.Name -contains 'sourceFreshSurvivalRuntime'){throw 'Already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
$manifest=gc "$q\source-fixture-rebase.json" -Raw|ConvertFrom-Json
$entries=@($manifest.candidateMetadata|%{[pscustomobject]@{file=$_.file;hash=$_.sha256}})
$sd='target\fresh-survival-inventory-private\release\source-data';if($entries.Count -ne 8){throw 'Unexpected source profile manifest count'}
foreach($e in $entries){if((Get-FileHash -LiteralPath (Join-Path $sd $e.file)).Hash -ne $e.hash -or !(Test-Path -LiteralPath (Join-Path 'target\release\source-data' $e.file))){throw "Source profile invalid $($e.file)"}}
$delta=Compare-Object (FileManifest 'target\release\source-data') (FileManifest $sd)
$actualNames=@($delta|%{($_.InputObject -split '\|')[0]}|Sort-Object -Unique)
if(@($delta).Count -ne 0){throw 'Unexpected metadata delta: fresh player patch must retain every source state profile'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-1791-fresh-survival';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='17.9.1-dev';verifiedExeSha256=$new;nativeTests=288;sourceModes=4;sourceFreshInventoryRows=172;sourceTotalEmptyRows=392;nativeSupportedSlots=37;runtimeProof=$actual;limitations=@('Only actual new Survival inventory initialization; existing saves, demo spawn and terrain untouched. Native extra equipment slots/modes, bonus chest and complete GUI parity deferred; existing inventory player 3D preview not implemented. Reopen inventory state exact, full RGB not equal in animated water region; no source fluid phase parity claim.')}
$contract|Add-Member -NotePropertyName sourceFreshSurvivalRuntime -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\native-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
Copy-Item -LiteralPath 'target\release\source-data' -Destination "$rb\source-data" -Recurse;$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};foreach($e in $entries){Copy-Item -LiteralPath "target\fresh-survival-inventory-private\release\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force;if((Get-FileHash "target\release\source-data\$($e.file)").Hash -ne $e.hash){throw 'Metadata install mismatch'}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}
catch{foreach($e in $entries){Copy-Item -LiteralPath "$rb\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force};if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '17.9.1-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"











