param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Permanent stale promotion hold missing'}
$q='qa\milestone-348dev-noncube-crack-runtime-native'
$focus='qa\milestone-348dev-noncube-crack-runtime-native-focused'
$light='qa\milestone-348dev-noncube-crack-runtime-native-light-focused'
$extended='qa\milestone-348dev-noncube-crack-runtime-native-extended-moody'
$exe='target\release\xyocraft2641.exe';$candidate='target\noncube-crack-runtime-private\release\xyocraft2641.exe'
$new=(Get-FileHash $candidate).Hash;if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'focused','light','extended'){if((gc "$q\private-noncube-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-noncube-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
$full=gc "$q\private-noncube-full.log" -Raw
if((gc "$q\private-noncube-full-exit.txt" -Raw).Trim() -ne '0' -or $full -notmatch '273 passed; 0 failed' -or $full -notmatch 'source_shears_canonical_profiles8_actual20_exact_drops16_random_class4_wear20=true' -or $full -notmatch 'source_player_gate_actual_client28_deterministic_drops10_random_loot_class18_wear28_exact=true'){throw 'Missing exact shears and inherited gate full regression'}
if((gc "$focus\noncube-crack-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Missing actual camera proof'}
$actual=gc "$focus\native-noncube-crack-proof.txt" -Raw
foreach($v in 'normal_source_world=true','ordinary_crumbling=true','improved_transparency=false','forced_stage_is_renderer_isolation_not_gameplay=true','fixed_selection=true','calls_to_stage=24','actual_break_calls=46 wear=1 drop_source=true release_clears=true switch_target_clears=true occluder_pair_captured=true'){if($actual -notmatch ([regex]::Escape($v))){throw "Missing actual $v"}}
foreach($model in 'pointed','slab','stair','grass','fern','tall','large-fern'){foreach($phase in 'before','forced-stage5','cleared'){if(!(Test-Path "$focus\native-crack-$model-$phase.bmp")){throw "Missing actual $model $phase"}}}
foreach($n in 'native-crack-pointed-actual-stage.bmp','native-crack-pointed-actual-broken.bmp','native-crack-pointed-actual-release.bmp','native-crack-actual-switch-target.bmp','native-crack-occluded-before.bmp','native-crack-occluded-forced-stage5.bmp'){if(!(Test-Path "$focus\$n")){throw "Missing actual $n"}}
if($full -notmatch 'source_crack_geometry_states222_quads2288_vertices9152_original_face_uv_exact=true' -or $full -notmatch 'source_grass_fern_model_offsets1200_fixed_selection_empty_collision_exact=true'){throw 'Missing original crack/offset source proof'}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Light source proof missing'}
if(@(Get-ChildItem $extended -Filter '*.bmp' -File).Count -ne 127){throw 'Extended count missing'}
if(@(Get-Content "$q\noncube-lossless-exports\rgb-proof.tsv").Count -ne 49){throw 'Lossless export proof missing'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '17.4.3-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Missing independent approval'}
$old='E0CFE8DD2E1FD7223F4AF9B0C75A6698D92B4F59FC1D0662687FF177C3145232';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceShearsHarvestCorrectness.checkpoint -ne '17.4.2-dev' -or $contract.sourceShearsHarvestCorrectness.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected predecessor'}
if($contract.PSObject.Properties.Name -contains 'sourceNoncubeCrack'){throw 'Already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
$entries=@()
$delta=Compare-Object (FileManifest 'target\release\source-data') (FileManifest 'target\noncube-crack-runtime-private\release\source-data');if(@($delta).Count -ne 0){throw 'Unexpected metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-1743-noncube-final';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='17.4.3-dev';verifiedExeSha256=$new;nativeTests=273;sourcePlantOffsets=1200;sourceGeometryStatePositions=222;sourceGeometryQuads=2288;sourceGeometryVertices=9152;runtimeModels=7;runtimeProof=$actual;limitations=@('Ordinary crumbling only, source geometry/decal UV and plant model offset, fixed selection; actual pointed dripstone mining/release/switch target and occlusion. Forced stage5 is renderer isolation. Improved transparency OIT and full Java client visual parity not claimed.')}
$contract|Add-Member -NotePropertyName sourceNoncubeCrack -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\native-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
Copy-Item -LiteralPath 'target\release\source-data' -Destination "$rb\source-data" -Recurse;$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};foreach($e in $entries){Copy-Item -LiteralPath "target\noncube-crack-runtime-private\release\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force;if((Get-FileHash "target\release\source-data\$($e.file)").Hash -ne $e.hash){throw 'Metadata install mismatch'}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}
catch{foreach($e in $entries){Copy-Item -LiteralPath "$rb\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force};if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '17.4.3-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"



