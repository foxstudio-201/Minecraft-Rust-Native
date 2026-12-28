param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Stale promotion hold missing'}
$q='qa\milestone-170dev-birch-worldgen-reference';$focus='qa\milestone-170dev-birch-worldgen-camera-focused';$light='qa\milestone-170dev-birch-worldgen-camera-light-focused';$extended='qa\milestone-170dev-birch-worldgen-camera-extended-moody';$exe='target\release\xyocraft2641.exe';$candidate='target\birch-worldgen-camera-private\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'birch-worldgen','light','extended'){if((gc "$q\private-camera-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-camera-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
if((gc "$q\private-camera-full-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-camera-full.log" -Raw) -notmatch '238 passed; 0 failed'){throw 'Full regression missing'}
if((gc "$focus\birch-worldgen-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual random sapling proof missing'}
$actual=gc "$focus\native-birch-worldgen-proof.txt" -Raw;foreach($v in 'normal_source_world=true','diagnostic_platform=false','natural_source_stage9_indices=26,27','exact_sampled_cells=977','leaf_queue_saved=true','height=7','height=11','full_tree_in_frame=true','save_reopen_exact=true'){if($actual -notmatch $v){throw "Missing actual $v"}}
foreach($f in 'native-birch-forest-natural.bmp','native-birch-forest-reopened.bmp','native-old-growth-birch-natural.bmp','native-old-growth-birch-reopened.bmp'){if(!(Test-Path "$focus\$f")){throw "Missing actual $f"}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Source weather light visual proof missing'}
if(@(Get-ChildItem "$extended" -Filter '*.bmp' -File).Count -ne 127){throw 'Missing 127 extended captures'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '16.5-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Independent exact review missing'}
$old='33533B46FEDE5B85B3788E69B42A79507D6F001CDBDDE05B7119B262F977D900';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceFallenBirchFeature.checkpoint -ne '16.4-dev' -or $contract.sourceFallenBirchFeature.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
if($contract.PSObject.Properties.Name -contains 'sourceBirchNaturalWorldgen'){throw 'Checkpoint already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
if(Compare-Object (FileManifest 'target\release\source-data') (FileManifest 'target\birch-worldgen-camera-private\release\source-data')){throw 'Unexpected metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-165-camera-final';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint="16.5-dev";verifiedExeSha256=$new;nativeTests=238;sourceNaturalStage9Indices=@(26,27);runtimeProof=$actual;sourceSampledNaturalCells=977;limitations=@("Original natural birch and old-growth birch tested sampled seeds and regions; other biome families, bee AI and all original game content are incomplete.")}
$contract|Add-Member -NotePropertyName sourceBirchNaturalWorldgen -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\visual-camera-final-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '16.5-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"


