$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-126dev-oit-live-final';$ref='qa\milestone-129dev-oit-reference'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full source GPU regression not passed'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$old='A7AD2F3BEA39C5930AE363D62D06D599E452ACC86501AEEABB76F0418734693A';$new=(Get-FileHash $candidate).Hash
if((Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical file'}
$log=Get-Content "$ref\regression-final-stdout.log" -Raw;if($log -notmatch '107 passed; 0 failed' -or $log -notmatch $new){throw 'Native test count or candidate SHA mismatch'}
$horizon=Get-Content "$q\native-oit-horizon-proof.txt" -Raw;$wet=Get-Content "$q\native-oit-wet-proof.txt" -Raw;$shader=Get-Content "$q\source-oit-gpu-proof.txt" -Raw;$gui=Get-Content "$q\native-video-settings-proof.txt" -Raw
if(!$horizon.Contains('clouds_behind_opaque: 45052') -or !$wet.Contains('source_generated_unedited_water_surface_cells=51416') -or !$wet.Contains('source_fluid_same_mesh_across_classic_and_all_oit_passes=true') -or !$gui.Contains('improved_transparency_input=true') -or !$shader.Contains('72')){throw 'Source OIT proof missing'}
if(Test-Path 'qa\rollback-126dev'){throw 'Rollback exists'}
New-Item -ItemType Directory -Path 'qa\rollback-126dev'|Out-Null;Copy-Item -LiteralPath $exe -Destination 'qa\rollback-126dev\xyocraft2641.exe';if((Get-FileHash 'qa\rollback-126dev\xyocraft2641.exe').Hash -ne $old){throw 'Rollback failed'}
$contract=Get-Content 'xyolauncher-native.json' -Raw|ConvertFrom-Json
$record=[ordered]@{checkpoint='12.6-dev';verifiedExeSha256=$new;nativeTests=107;sourceOriginalOitGpuCases=72;sourceOriginalOitGpuMax8bitError=1;sourceGeneratedUneditedWaterSurfaceCells=51416;liveWaterAndWeatherOit=$true;actualCloudDepthOcclusion=$true;actualVideoSettingsAndPersistence=$true;horizonProof=$horizon;wetProof=$wet;shaderProof=$shader;guiProof=$gui;notComplete=@('Glass, entities and arbitrary translucent particles not routed yet','Full Java client horizon pixel comparison, renderer resize QA, medium fog, water tint and lighting, all graphics/gameplay and full render distance')}
$contract|Add-Member -NotePropertyName sourceOrderIndependentTransparency -NotePropertyValue $record;Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical promotion failed'};$contract|ConvertTo-Json -Depth 60|Set-Content 'xyolauncher-native.json' -Encoding utf8
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '12.6-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git snapshot failed'};$new
