param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Stale promotion hold missing'}
$q='qa\milestone-169dev-fallen-birch-reference';$focus='qa\milestone-169dev-fallen-birch-single-count-focused';$light='qa\milestone-169dev-fallen-birch-single-count-light-focused';$extended='qa\milestone-169dev-fallen-birch-single-count-extended-moody';$exe='target\release\xyocraft2641.exe';$candidate='target\fallen-birch-single-count-private\release\xyocraft2641.exe';$new=(Get-FileHash $candidate).Hash
if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'fallen-birch','light','extended'){if((gc "$q\private-single-count-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-single-count-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
if((gc "$q\private-single-count-full-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-single-count-full.log" -Raw) -notmatch '234 passed; 0 failed'){throw 'Full regression missing'}
if((gc "$focus\fallen-birch-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual random sapling proof missing'}
$actual=gc "$focus\native-fallen-birch-proof.txt" -Raw;foreach($v in 'normal_source_world=true','source_trees_birch_placed_seed0=true','exact_source_cells=424','horizontal_logs=6','original_rng=-3149882922350045506','save_reopen_exact=true'){if($actual -notmatch $v){throw "Missing actual $v"}}
foreach($f in 'native-fallen-birch-log.bmp','native-fallen-birch-reopened.bmp'){if(!(Test-Path "$focus\$f")){throw "Missing actual $f"}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Source weather light visual proof missing'}
if(@(Get-ChildItem "$extended" -Filter '*.bmp' -File).Count -ne 127){throw 'Missing 127 extended captures'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '16.4-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Independent exact review missing'}
$old='3C0199F6F0831299F92B35DEADFAFE7E3AB33D9F27A387F590588ECC95BA1BD9';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceBirchSaplingGrowth.checkpoint -ne '16.3-dev' -or $contract.sourceBirchSaplingGrowth.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
if($contract.PSObject.Properties.Name -contains 'sourceFallenBirchFeature'){throw 'Checkpoint already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
if(Compare-Object (FileManifest 'target\release\source-data') (FileManifest 'target\fallen-birch-single-count-private\release\source-data')){throw 'Unexpected metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-164-single-count-final';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint="16.4-dev";verifiedExeSha256=$new;nativeTests=234;sourceFallenBirchCases=672;sourceBirchSelectors=1536;sourceBirchPlacedCases=640;sourceBirchPlacedChanges=233871;sourcePlacedHivePayloads=11;fullUpFarmlandPair=2;runtimeProof=$actual;limitations=@("Original regular and tall birch placed features verified; natural forest generator activation is next checkpoint.","Other tree species and bee entity AI remain incomplete. No Java world/launcher changes.")}
$contract|Add-Member -NotePropertyName sourceFallenBirchFeature -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\visual-single-count-final-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}catch{if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '16.4-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"


