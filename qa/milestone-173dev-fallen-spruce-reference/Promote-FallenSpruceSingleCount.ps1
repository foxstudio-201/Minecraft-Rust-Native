param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Stale promotion hold missing'}
$q='qa\milestone-173dev-fallen-spruce-reference';$focus='qa\milestone-173dev-fallen-spruce-single-count-focused';$light='qa\milestone-173dev-fallen-spruce-single-count-light-focused';$extended='qa\milestone-173dev-fallen-spruce-single-count-extended-moody';$exe='target\release\xyocraft2641.exe';$candidate='target\fallen-spruce-single-count-private\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'fallen-spruce','light','extended'){if((gc "$q\private-single-count-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-single-count-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
if((gc "$q\private-single-count-full-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-single-count-full.log" -Raw) -notmatch '252 passed; 0 failed'){throw 'Full regression missing'}
if((gc "$focus\fallen-spruce-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual random sapling proof missing'}
$actual=gc "$focus\native-fallen-spruce-proof.txt" -Raw;foreach($v in 'source_direct_seed_minus31_scene0=true','source_cells=6','horizontal_logs=4','red_mushroom=1','next_rng=8710986362378717746','save_reopen_exact=true','diagnostic_platform=true','natural_worldgen_deferred=true'){if($actual -notmatch $v){throw "Missing actual $v"}}
foreach($f in 'native-fallen-spruce-direct.bmp','native-fallen-spruce-side.bmp','native-fallen-spruce-reopened.bmp'){if(!(Test-Path "$focus\$f")){throw "Missing actual $f"}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Source weather light visual proof missing'}
if(@(Get-ChildItem "$extended" -Filter '*.bmp' -File).Count -ne 127){throw 'Missing 127 extended captures'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '16.8-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Independent exact review missing'}
$old='2BD3D76B7A3788B7CB1BA8191DEDA869C4E38CE6398F2CA4316175E06705A751';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceGiantSpruceSapling.checkpoint -ne '16.7-dev' -or $contract.sourceGiantSpruceSapling.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
if($contract.PSObject.Properties.Name -contains 'sourceFallenSpruceFeature'){throw 'Checkpoint already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
if(Compare-Object (FileManifest 'target\release\source-data') (FileManifest 'target\fallen-spruce-single-count-private\release\source-data')){throw 'Unexpected metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-168-single-count-final';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint="16.8-dev";verifiedExeSha256=$new;nativeTests=252;sourceRuntimeChanges=6;runtimeProof=$actual;limitations=@("Original direct fallen spruce feature, horizontal logs, stump and red mushroom, source RNG and save/reopen fixture; natural forest distribution and complete game content remain incomplete.")}
$contract|Add-Member -NotePropertyName sourceFallenSpruceFeature -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\visual-single-count-final-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '16.8-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"


