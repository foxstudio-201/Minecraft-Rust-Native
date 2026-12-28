$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-124dev-cloud-live-final';$ref='qa\milestone-124dev-cloud-reference'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full source GPU regression not passed'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$old='AA08B826E0FE96D14E5BDBFCCA802223AF67CCA2A7C9FFD252A784D01876C086';$new=(Get-FileHash $candidate).Hash
if((Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical file'}
$log=Get-Content "$ref\regression-final-stdout.log" -Raw;if($log -notmatch '101 passed; 0 failed' -or $log -notmatch $new){throw 'Native test count or candidate SHA mismatch'}
$proof=Get-Content "$q\native-cloud-runtime-proof.txt" -Raw
foreach($line in @('actual_normal_world=true','source_cloud_mask_loaded=true','source_classic_cloud_pipeline=true','source_cloud_projection=true','source_cloud_pixels_changed=true','source_cloud_tick_boundary_continuity=true','source_cloud_scroll_same_mesh=true','world_geometry_unchanged=true')){if(!$proof.Contains($line)){throw "Source cloud proof missing $line"}}
if(Test-Path 'qa\rollback-124dev'){throw 'Rollback exists'}
New-Item -ItemType Directory -Path 'qa\rollback-124dev'|Out-Null;Copy-Item -LiteralPath $exe -Destination 'qa\rollback-124dev\xyocraft2641.exe';if((Get-FileHash 'qa\rollback-124dev\xyocraft2641.exe').Hash -ne $old){throw 'Rollback failed'}
$contract=Get-Content 'xyolauncher-native.json' -Raw|ConvertFrom-Json
$record=[ordered]@{checkpoint='12.4-dev';verifiedExeSha256=$new;nativeTests=101;sourceOccupiedCloudCells=18103;sourceMeshCases=180;sourceMeshFaces=1275623;sourcePrepareCases=120;sourcePrepareFaces=5058165;sourceProjectionCases=240;sourceProjectionMaxError=2.3841858e-7;sourceEnvironmentSamples=120002;sourcePartialColorSamples=4960;actualClassicCloudPipeline=$true;runtimeProof=$proof;notComplete=@('Source original Improved Fog and Improved Transparency/OIT branches, cloud depth blend targets, actual Java horizon image comparison','Full source sky, original shaders and GUI setting controls, complete graphics and gameplay')}
$contract|Add-Member -NotePropertyName sourceClassicCloudRenderer -NotePropertyValue $record;Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical promotion failed'};$contract|ConvertTo-Json -Depth 60|Set-Content 'xyolauncher-native.json' -Encoding utf8
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '12.4-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git snapshot failed'};$new
