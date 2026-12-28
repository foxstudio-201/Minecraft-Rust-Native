param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Permanent stale promotion hold missing'}
$q='qa\milestone-175dev-spruce-worldgen-reference'
$focus='qa\milestone-175dev-spruce-worldgen-camera-focused'
$light='qa\milestone-175dev-spruce-worldgen-camera-light-focused'
$extended='qa\milestone-175dev-spruce-worldgen-camera-extended-moody'
$exe='target\release\xyocraft2641.exe';$candidate='target\spruce-worldgen-camera-private\release\xyocraft2641.exe'
$new=(Get-FileHash $candidate).Hash;if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'spruce-worldgen','light','extended'){if((gc "$q\private-camera-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-camera-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
$full=gc "$q\private-camera-full.log" -Raw
if((gc "$q\private-camera-full-exit.txt" -Raw).Trim() -ne '0' -or $full -notmatch '257 passed; 0 failed' -or $full -notmatch 'exact_combined_changed_cells=139979 large_cells=8188' -or $full -notmatch 'v25_border_preserved_cells=196608'){throw 'Missing exact full regression/source migration'}
if((gc "$focus\spruce-worldgen-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Missing actual camera proof'}
$actual=gc "$focus\native-spruce-worldgen-proof.txt" -Raw
foreach($v in 'normal_source_world=true','diagnostic_platform=false','exact_sampled_cells=3386','safe_source_derived_all_five_cameras=true','all_five_same_view_reopen=true','natural_terrain_unmodified=true','original_leaf_queue_save_reopen=true'){if($actual -notmatch $v){throw "Missing actual $v"}}
foreach($n in 'taiga','snowy-taiga','old-pine','old-spruce','grove'){foreach($phase in 'natural','reopened'){if(!(Test-Path "$focus\native-$n-spruce-$phase.bmp")){throw "Missing real $n $phase"}}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Light source proof missing'}
if(@(Get-ChildItem $extended -Filter '*.bmp' -File).Count -ne 127){throw 'Extended count missing'}
if(@(Get-Content "$q\camera-lossless-exports\rgb-proof.tsv").Count -ne 32){throw 'Lossless export proof missing'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '17.0-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Missing independent approval'}
$old='688230AEA4A0C1661F729F3F36E3F01BBB336A5BEFDE6BA7A30B5F7C65EDA099';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceFarmlandNeighbor.checkpoint -ne '16.9-dev' -or $contract.sourceFarmlandNeighbor.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected predecessor'}
if($contract.PSObject.Properties.Name -contains 'sourceSpruceNaturalWorldgen'){throw 'Already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
if(Compare-Object (FileManifest 'target\release\source-data') (FileManifest 'target\spruce-worldgen-camera-private\release\source-data')){throw 'Unexpected source metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-170-spruce-camera-final';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='17.0-dev';verifiedExeSha256=$new;nativeTests=257;originalStage9Indices=@(44,45,46,47,49);sourceCombinedChangedCells=139979;sourceCombinedTreeStates=8188;sourceStage9GrassTraces=540;actualSampledCells=3386;preservedV25BorderCells=196608;runtimeProof=$actual;limitations=@('Original spruce and pine natural selectors and save boundary for tested Overworld regions; complete terrain and game content remain incomplete.','Fixed radius-2 native mesh view clips distant cross-chunk canopy at render boundary; actual source trunk data verified beyond visible radius. No original render-distance parity claim.')}
$contract|Add-Member -NotePropertyName sourceSpruceNaturalWorldgen -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\visual-camera-final-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}
catch{if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '17.0-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"
