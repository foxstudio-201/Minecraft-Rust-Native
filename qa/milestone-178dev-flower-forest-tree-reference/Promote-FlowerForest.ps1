param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Permanent stale promotion hold missing'}
$q='qa\milestone-178dev-flower-forest-tree-reference'
$focus='qa\milestone-178dev-flower-forest-single-count-focused'
$light='qa\milestone-178dev-flower-forest-single-count-light-focused'
$extended='qa\milestone-178dev-flower-forest-single-count-extended-moody'
$exe='target\release\xyocraft2641.exe';$candidate='target\flower-forest-single-count-private\release\xyocraft2641.exe'
$new=(Get-FileHash $candidate).Hash;if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'flower-forest','light','extended'){if((gc "$q\private-single-count-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-single-count-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
$full=gc "$q\private-single-count-full.log" -Raw
if((gc "$q\private-single-count-full-exit.txt" -Raw).Trim() -ne '0' -or $full -notmatch '263 passed; 0 failed' -or $full -notmatch 'exact_combined_changed_cells=102518 large_cells=5351' -or $full -notmatch 'v27_border_preserved_cells=196608'){throw 'Missing exact full regression/source migration'}
if((gc "$focus\flower-forest-worldgen-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Missing actual camera proof'}
$actual=gc "$focus\native-flower-forest-worldgen-proof.txt" -Raw
foreach($v in 'normal_source_world=true','diagnostic_platform=false','exact_sampled_cells=310','source_nest=(17799,65,9535)','original_nest_occupants=128,600;1,600','queue_and_payload_save_reopen_exact=true','flower_placement_and_bee_ai_deferred=true'){if($actual -notmatch ([regex]::Escape($v))){throw "Missing actual $v"}}
foreach($n in 'native-flower-forest-nest.bmp','native-flower-forest-nest-reopened.bmp','native-flower-forest-canopy.bmp'){if(!(Test-Path "$focus\$n")){throw "Missing actual $n"}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Light source proof missing'}
if(@(Get-ChildItem $extended -Filter '*.bmp' -File).Count -ne 127){throw 'Extended count missing'}
if(@(Get-Content "$q\camera-lossless-exports\rgb-proof.tsv").Count -ne 25){throw 'Lossless export proof missing'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '17.2-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Missing independent approval'}
$old='0238A3E030C558C1F5F5DCD33E3AC1792CF2B3739C62D10ABCAC8B8E08FCD43B';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceWindsweptNaturalWorldgen.checkpoint -ne '17.1-dev' -or $contract.sourceWindsweptNaturalWorldgen.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected predecessor'}
if($contract.PSObject.Properties.Name -contains 'sourceFlowerForestNaturalWorldgen'){throw 'Already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
if(Compare-Object (FileManifest 'target\release\source-data') (FileManifest 'target\flower-forest-single-count-private\release\source-data')){throw 'Unexpected source metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-172-flower-forest-final';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='17.2-dev';verifiedExeSha256=$new;nativeTests=263;originalStage9Indices=@(22);sourceCombinedChangedCells=102518;sourceCombinedTreeStates=5351;sourceStage9GrassTraces=132;actualSampledCells=310;preservedV27BorderCells=196608;runtimeProof=$actual;limitations=@('Original Flower Forest natural oak and birch selector and generated bee nest occupant data; flower generation and live bee AI are not part of this checkpoint.','Fixed radius-2 native mesh view limits distant visibility; no full original client render-distance parity claim.')}
$contract|Add-Member -NotePropertyName sourceFlowerForestNaturalWorldgen -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\visual-single-count-final-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}
catch{if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '17.2-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"
