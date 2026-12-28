param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Permanent stale promotion hold missing'}
$q='qa\milestone-177dev-windswept-tree-reference'
$focus='qa\milestone-177dev-windswept-camera-focused'
$light='qa\milestone-177dev-windswept-camera-light-focused'
$extended='qa\milestone-177dev-windswept-camera-extended-moody'
$exe='target\release\xyocraft2641.exe';$candidate='target\windswept-camera-private\release\xyocraft2641.exe'
$new=(Get-FileHash $candidate).Hash;if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'windswept','light','extended'){if((gc "$q\private-camera-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-camera-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
$full=gc "$q\private-camera-full.log" -Raw
if((gc "$q\private-camera-full-exit.txt" -Raw).Trim() -ne '0' -or $full -notmatch '260 passed; 0 failed' -or $full -notmatch 'exact_combined_changed_cells=137238 large_cells=850' -or $full -notmatch 'v26_border_preserved_cells=196608'){throw 'Missing exact full regression/source migration'}
if((gc "$focus\windswept-worldgen-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Missing actual camera proof'}
$actual=gc "$focus\native-windswept-worldgen-proof.txt" -Raw
foreach($v in 'normal_source_world=true','diagnostic_platform=false','exact_sampled_cells=208','all_three_same_view_reopen=true','natural_terrain_unmodified=true','queue_save_reopen_exact=true'){if($actual -notmatch $v){throw "Missing actual $v"}}
foreach($n in 'west','high','low'){foreach($phase in 'natural','reopened'){if(!(Test-Path "$focus\native-windswept-$n-$phase.bmp")){throw "Missing real $n $phase"}}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Light source proof missing'}
if(@(Get-ChildItem $extended -Filter '*.bmp' -File).Count -ne 127){throw 'Extended count missing'}
if(@(Get-Content "$q\camera-lossless-exports\rgb-proof.tsv").Count -ne 28){throw 'Lossless export proof missing'}
$boundary='qa\milestone-269dev-windswept-boundary-review';if((gc "$boundary\source-exit.txt" -Raw).Trim() -ne '0' -or (gc "$boundary\native-boundary-exit.txt" -Raw).Trim() -ne '0' -or (gc "$boundary\native.stdout.log" -Raw) -notmatch 'rows=48510 air_mismatch=32 structural_air_mismatch=0'){throw 'Missing original terrain boundary evidence'}
foreach($v in @(@('source-boundary.tsv','0D75DD92FECBEEE6CFD84E58C06E9DD3DCA96A26267353861BBA2037BE5E7A50'),@('source-boundary-ray-review.tsv','3D1F409D92AF61333312FBC5BE6826B30DA48243C26A677D595FE820088CCD1C'),@('native-boundary-state-comparison.tsv','954A4AEAC6547586AE29589F61341DD0A060F4F5C076E7DCE1C481179F5275A2'),@('native-camera-boundary-rays.tsv','24B98483178939274A08A44FDBD0CAF297AD067E488A94F14879AE6DFC8222F6'))){if((Get-FileHash "$boundary\$($v[0])").Hash -ne $v[1]){throw 'Boundary evidence changed'}}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '17.1-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Missing independent approval'}
$old='7F8AFCC873FE7D247B4B02F6FFCAABEF2B4640ED5B340BA63EEEB88D8FB00C7F';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceSpruceNaturalWorldgen.checkpoint -ne '17.0-dev' -or $contract.sourceSpruceNaturalWorldgen.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected predecessor'}
if($contract.PSObject.Properties.Name -contains 'sourceWindsweptNaturalWorldgen'){throw 'Already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
if(Compare-Object (FileManifest 'target\release\source-data') (FileManifest 'target\windswept-camera-private\release\source-data')){throw 'Unexpected source metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-171-windswept-camera-final';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='17.1-dev';verifiedExeSha256=$new;nativeTests=260;originalStage9Indices=@(48);sourceCombinedChangedCells=137238;sourceCombinedTreeStates=850;sourceStage9GrassTraces=576;actualSampledCells=208;preservedV26BorderCells=196608;runtimeProof=$actual;limitations=@('Original Windswept selector index48, sampled natural spruce and v26 save boundary; complete terrain and game content remain incomplete.','Apparent suspended terrain is original Java noise/surface/carver geometry in sampled low view (48,510 cells comparison, zero structural air mismatch); 32 pre-feature air differences are short grass decoration. Six camera rays matched. Fixed native radius2 may cut terrain outside z=-256. No original view-distance parity claim.')}
$contract|Add-Member -NotePropertyName sourceWindsweptNaturalWorldgen -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\visual-camera-final-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}
catch{if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '17.1-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"
