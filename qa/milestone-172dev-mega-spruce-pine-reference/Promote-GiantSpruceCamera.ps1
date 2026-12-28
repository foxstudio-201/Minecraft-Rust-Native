param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Stale promotion hold missing'}
$q='qa\milestone-172dev-mega-spruce-pine-reference';$focus='qa\milestone-172dev-giant-spruce-camera-focused';$light='qa\milestone-172dev-giant-spruce-camera-light-focused';$extended='qa\milestone-172dev-giant-spruce-camera-extended-moody';$exe='target\release\xyocraft2641.exe';$candidate='target\mega-spruce-pine-camera-private\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'giant-spruce','light','extended'){if((gc "$q\private-camera-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-camera-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
if((gc "$q\private-camera-full-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-camera-full.log" -Raw) -notmatch '250 passed; 0 failed'){throw 'Full regression missing'}
if((gc "$focus\giant-spruce-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual random sapling proof missing'}
$actual=gc "$focus\native-giant-spruce-sapling-proof.txt" -Raw;foreach($v in 'normal_source_world=true','diagnostic_platform=true','two_by_two_sapling_across_chunk_boundary=true','actual_right_click_bonemeal=true','exact_original_changes=522','separate_origin_fixture_changes=510','four_saplings_camera=true','bone_meal_consumed_once=true','save_reopen_all_cells_and_leaf_queue_exact=true'){if($actual -notmatch $v){throw "Missing actual $v"}}
foreach($f in 'native-spruce-sapling-four-before.bmp','native-giant-spruce-grown.bmp','native-giant-spruce-reopened.bmp'){if(!(Test-Path "$focus\$f")){throw "Missing actual $f"}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Source weather light visual proof missing'}
if(@(Get-ChildItem "$extended" -Filter '*.bmp' -File).Count -ne 127){throw 'Missing 127 extended captures'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '16.7-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Independent exact review missing'}
$old='EDA1873DFD0EC2A8A707001F8CDDB2113D88C7B61A030D97F5FE63E289968B27';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceSprucePineFeature.checkpoint -ne '16.6-dev' -or $contract.sourceSprucePineFeature.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
if($contract.PSObject.Properties.Name -contains 'sourceGiantSpruceSapling'){throw 'Checkpoint already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
if(Compare-Object (FileManifest 'target\release\source-data') (FileManifest 'target\mega-spruce-pine-camera-private\release\source-data')){throw 'Unexpected metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-167-camera-final';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint="16.7-dev";verifiedExeSha256=$new;nativeTests=250;sourceRuntimeChanges=522;separateOriginFixtureChanges=510;runtimeProof=$actual;limitations=@("Original giant spruce sapling 2x2 growth, source right-click and source save/reopen fixture; natural spruce forest generation, all sapling species and complete game content remain incomplete.")}
$contract|Add-Member -NotePropertyName sourceGiantSpruceSapling -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\visual-camera-final-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '16.7-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"


