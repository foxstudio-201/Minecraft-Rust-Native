param([Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$CandidateSha256)
$ErrorActionPreference='Stop'
$root='D:\dev\26.4.1 Rust';Set-Location $root
$q="$root\qa\milestone-176dev-leaf-visual-reference";$candidate="$root\target\leaf-visual-canonical-final-private\release\xyocraft2641.exe";$exe="$root\target\release\xyocraft2641.exe";$old='8A4420579E2EA5F4D6EB3BF8DEFE5ACA0A6FB86E601A1B0AD40B83FC1B8D334A'
$contractPath="$root\xyolauncher-native.json";$contract=Get-Content -LiteralPath $contractPath -Raw -Encoding utf8|ConvertFrom-Json
if($contract.sourceFancyOak.checkpoint -ne '15.6-dev' -or $contract.sourceFancyOak.verifiedExeSha256 -ne $old -or (Get-FileHash -LiteralPath $exe).Hash -ne $old){throw 'Canonical is not the audited 15.6 release'}
if((Get-FileHash -LiteralPath $candidate).Hash -ne $CandidateSha256){throw 'Final candidate hash changed'}
foreach($f in 'private-canonical-final-build-exit.txt','private-canonical-final-full-exit.txt','private-canonical-final-light-actual-exit.txt','private-canonical-final-oak-actual-exit.txt'){if((Get-Content -LiteralPath "$q\$f" -Raw).Trim() -ne '0'){throw "Missing verified final $f"}}
if((Get-Content "$q\private-canonical-final-full.log" -Raw) -notmatch '196 passed; 0 failed'){throw 'Full source/native regression not verified'}
foreach($f in 'private-canonical-final-light-actual.log','private-canonical-final-oak-actual.log'){if((Get-Content "$q\$f" -Raw) -notmatch ([regex]::Escape($CandidateSha256))){throw "Actual final SHA missing $f"}}
$room="$root\qa\milestone-176dev-canonical-final-light-focused";$oak="$root\qa\milestone-176dev-canonical-final-oak-focused"
foreach($stage in 'emitter','removed','rebuild'){if((Get-Content "$room\stderr.log" -Raw) -notmatch ("source_room_actual_lightmap_levels_match="+$stage+':845')){throw "Source full room cells missing $stage"}}
if((Get-Content "$room\source-leaf-sampler-gpu-proof.txt" -Raw) -notmatch 'cases=96 compared_rgb_channels=4718592 changed_channels=0 max_channel_error=0'){throw 'Original default source shader GPU sampling missing'}
foreach($mode in 'default-ao','no-ao','moody','removed','removed-no-ao','reopened'){if((Get-Content "$room\native-room-vertex-$mode.txt" -Raw) -notmatch 'mismatches=0'){throw "Source room vertex mismatch $mode"};if((Get-Content "$room\source-derived-room-$mode-pixel-proof.txt" -Raw) -notmatch 'max_channel_error=[012](?:\s|$)'){throw "Source-derived same camera comparison missing $mode"}}
& pwsh -NoProfile -File "$root\tools\visual-qa\Assert-ReviewedCheckpoint.ps1" -Checkpoint '15.6.1-dev' -CandidateSha256 $CandidateSha256;if($LASTEXITCODE){throw 'Independent visual/content gate missing'}
if(!(Test-Path "$root\qa\leaf-visual-audit-hold.json")){throw 'Old promotion hold unexpectedly missing'}
foreach($p in Get-Process xyocraft2641 -ErrorAction SilentlyContinue){try{if($p.Path -eq $exe){throw 'Canonical game running; do not interrupt'}}catch{if($_ -match 'Canonical game running'){throw}}}
# Require exact identical source-data between final patch and previous release; this
# patch changes renderer/code only, never user saves, assets or launcher configuration.
$sd1="$root\target\release\source-data";$sd2="$root\target\leaf-visual-canonical-final-private\release\source-data"
function Manifest([string]$dir){$prefix=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $prefix -File -Recurse|ForEach-Object{"$($_.FullName.Substring($prefix.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
if((Compare-Object (Manifest $sd1) (Manifest $sd2))){throw 'Canonical correction source-data differs; inspect before install'}
$src="$root\src";$final="$q\canonical-final-run\src";$rollback="$root\qa\rollback-1561-visual-fix"
foreach($path in @($src,$final,$rollback)){if(!([IO.Path]::GetFullPath($path)).StartsWith($root+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Source move path outside project'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final -or (Test-Path $rollback)){throw 'Source/rollback path unexpected'}
New-Item -ItemType Directory -Path $rollback|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath $contractPath -Destination "$rollback\xyolauncher-native.json"
if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback binary hash mismatch'}
$activeManifest=Manifest $src;$finalManifest=Manifest $final
$activeManifest|Set-Content "$rollback\active15.7-source-sha.txt";$finalManifest|Set-Content "$rollback\canonical-final-source-sha.txt"
# Preserve the active 15.7 stage source separately; no deletion.
$record=[ordered]@{checkpoint='15.6.1-dev';verifiedExeSha256=$CandidateSha256;supersededExeSha256=$old;nativeTests=196;sourceLeafColorRows=204;sourceLeafMipRgbaLevels=15;sourceLeafSamplerGpuCases=96;sourceLeafSamplerComparedChannels=4718592;sourceLeafSamplerMaxChannelError=0;sourceRoomInteriorCells=2535;sourceAOModelVertices=15360;sourceClientFlickerBitCases=1792;sourceRoomVisualScope='Direct Java ModelBlockRenderer vertex records + original GPU lightmap, same native geometry and texture rasterizer';review='Independent exact SHA visual/content gate';limitations=@('Canonical 15.6 contains oak/fancy oak gameplay only; birch and spruce content remains in later checkpoints, not silently promoted.','Original vanilla default source derivative sampling is integrated for leaf world rendering; RGSS/anisotropic user settings, other material mip pipelines and full original client-frame parity remain open.','Same-view light reference is source-derived, not a full official Java client screenshot. No shaderpack/Iris, player save or launcher changes.')}
$contract.sourceFancyOak|Add-Member -NotePropertyName supersededVisualExeSha256 -NotePropertyValue $old
$contract.sourceFancyOak.verifiedExeSha256=$CandidateSha256
if($contract.PSObject.Properties.Name -contains 'visualLeafLightingFix'){throw 'Patch record already present'}
$contract|Add-Member -NotePropertyName visualLeafLightingFix -NotePropertyValue $record
try{
 Move-Item -LiteralPath $src -Destination "$rollback\active15.7-src"
 if(Compare-Object $activeManifest (Manifest "$rollback\active15.7-src")){throw 'Preserved active source hash mismatch'}
 Copy-Item -LiteralPath $final -Destination $src -Recurse
 if(Compare-Object $finalManifest (Manifest $src)){throw 'Canonical source copy mismatch'}
 Copy-Item -LiteralPath $candidate -Destination $exe -Force
 if((Get-FileHash -LiteralPath $exe).Hash -ne $CandidateSha256){throw 'Canonical binary mismatch'}
 [IO.File]::WriteAllText($contractPath,($contract|ConvertTo-Json -Depth 60),[Text.UTF8Encoding]::new($false))
}catch{
 if(Test-Path "$rollback\active15.7-src"){
  if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rollback\failed-canonical-src"}
  Move-Item -LiteralPath "$rollback\active15.7-src" -Destination $src
 }
 Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force
 Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination $contractPath -Force
 throw
}
& pwsh -NoProfile -File "$root\tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1" -Checkpoint '15.6.1-dev' -VerifiedExeSha256 $CandidateSha256
if($LASTEXITCODE){throw 'Canonical installed but Git capture failed: report and repair before publication'}
"CANONICAL_VISUAL_PATCH_15.6.1_SHA256=$CandidateSha256; old promotion HOLD retained; preserve active15.7 source rollback"
