param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Permanent stale promotion hold missing'}
$q='qa\milestone-376dev-noise-flower-harvest-rebase'
$focus='qa\milestone-376dev-noise-flower-harvest-rebase-focused'
$light='qa\milestone-376dev-noise-flower-harvest-rebase-light-focused'
$extended='qa\milestone-376dev-noise-flower-harvest-rebase-extended-moody'
$exe='target\release\xyocraft2641.exe';$candidate='target\noise-flower-harvest-rebase-private\release\xyocraft2641.exe'
$new=(Get-FileHash $candidate).Hash;if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'noise-flower','light','extended'){if((gc "$q\private-rebase-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-rebase-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
$full=gc "$q\private-rebase-full.log" -Raw
if((gc "$q\private-rebase-full-exit.txt" -Raw).Trim() -ne '0' -or $full -notmatch '278 passed; 0 failed' -or $full -notmatch 'source_shears_canonical_profiles8_actual20_exact_drops16_random_class4_wear20=true' -or $full -notmatch 'source_player_gate_actual_client28_deterministic_drops10_random_loot_class18_wear28_exact=true'){throw 'Missing exact shears and inherited gate full regression'}
if((gc "$focus\noise-flowers-worldgen-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Missing actual camera proof'}
$actual=gc "$focus\native-noise-flowers-worldgen-proof.txt" -Raw
foreach($v in 'normal_source_world=true','diagnostic_platform=false','natural_stage9_index=23','source_sampled_single_flowers=123','queue_payload_and_flower_save_reopen_exact=true','old_v29_generator_separate=true'){if($actual -notmatch ([regex]::Escape($v))){throw "Missing actual $v"}}
foreach($n in 'native-noise-flowers-forest.bmp','native-noise-flowers-pair.bmp','native-noise-flowers-pair-reopened.bmp'){if(!(Test-Path "$focus\$n")){throw "Missing actual $n"}}
foreach($m in 'source_crack_geometry_states222_quads2288_vertices9152_original_face_uv_exact=true','source_grass_fern_model_offsets1200_fixed_selection_empty_collision_exact=true','source_single_flower_placement=576 raw_cleanup=16 loot=32 bone_meal=0 survival_break=8 registry_states=15 items=12','source_single_flower_placement_deferred_moss=64','source_single_flower_actual_right_click=true save_reopen=true creative_no_drop=true','source_creative_actual_click_all_catalog_ids=156 boundary_empty_slot_rejected=true all_four_ores_same_visible_page=11','source_flower_noise_placed_runs=640 successes=580 exact_changed_cells=19352 exact_rng=true source_stage9_index=23 unique_source_flower_states=10','source_v30_noise_flower_new_cells=63 v29_border_preserved_cells=196608 natural_oxeye_support_drop_once=true source_queue_nest_payload_save_reopen=true wrong_v29_marker_rejected=true'){if($full -notmatch ([regex]::Escape($m))){throw "Missing source inherited/full marker $m"}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Light source proof missing'}
if(@(Get-ChildItem $extended -Filter '*.bmp' -File).Count -ne 127){throw 'Extended count missing'}
if(@(Get-Content "$q\noise-flower-rebase-lossless-exports\rgb-proof.tsv").Count -ne 25){throw 'Lossless export proof missing'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '17.6-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Missing independent approval'}
$old='19EBF779A80996249964E677F0949640DDB40F273A129F0895B50C0B90BAF290';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceSingleFlowerRuntime.checkpoint -ne '17.5-dev' -or $contract.sourceSingleFlowerRuntime.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected predecessor'}
if($contract.PSObject.Properties.Name -contains 'sourceNoiseFlowerRuntime'){throw 'Already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
$manifest=gc "$q\source-fixture-rebase.json" -Raw|ConvertFrom-Json
$entries=@($manifest.candidateMetadata|%{[pscustomobject]@{file=$_.file;hash=$_.sha256}})
$sd='target\noise-flower-harvest-rebase-private\release\source-data';if($entries.Count -ne 8){throw 'Unexpected source profile manifest count'}
foreach($e in $entries){if((Get-FileHash -LiteralPath (Join-Path $sd $e.file)).Hash -ne $e.hash -or !(Test-Path -LiteralPath (Join-Path 'target\release\source-data' $e.file))){throw "Source profile invalid $($e.file)"}}
$delta=Compare-Object (FileManifest 'target\release\source-data') (FileManifest $sd)
$actualNames=@($delta|%{($_.InputObject -split '\|')[0]}|Sort-Object -Unique)
if(@($delta).Count -ne 0){throw 'Unexpected metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-176-noise-flower-rebase';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='17.6-dev';verifiedExeSha256=$new;nativeTests=278;sourcePlacedRuns=640;sourcePlacedSuccess=580;sourcePlacedChangedCells=19352;sourceCombinedTraces=132;sourceCombinedCells=102888;sourceNaturalSampled=123;sourceV30NewCells=63;priorV29CellsPreserved=196608;runtimeProof=$actual;limitations=@('Natural single flowers source stage9 index23. Actual four sampled species 123 states; direct Java overlap43/43, others native reopen only. No claim all eight naturally visible or full graphics/worldgen parity. Inherited player gate, shears, ordinary noncube crack and flowers lifecycle.')}
$contract|Add-Member -NotePropertyName sourceNoiseFlowerRuntime -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\native-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
Copy-Item -LiteralPath 'target\release\source-data' -Destination "$rb\source-data" -Recurse;$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};foreach($e in $entries){Copy-Item -LiteralPath "target\noise-flower-harvest-rebase-private\release\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force;if((Get-FileHash "target\release\source-data\$($e.file)").Hash -ne $e.hash){throw 'Metadata install mismatch'}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}
catch{foreach($e in $entries){Copy-Item -LiteralPath "$rb\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force};if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '17.6-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"






