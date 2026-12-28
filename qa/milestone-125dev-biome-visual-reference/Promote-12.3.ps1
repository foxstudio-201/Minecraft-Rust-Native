$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-123dev-biome-visual-live-final';$ref='qa\milestone-125dev-biome-visual-reference'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full source GPU regression not passed'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$old='13907E79B9E644815815D04C7D616319A23EAE7736740743680BD8D3B7CD603D';$new=(Get-FileHash $candidate).Hash
if((Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical file'}
$log=Get-Content "$ref\regression-final-stdout.log" -Raw;if($log -notmatch '95 passed; 0 failed' -or $log -notmatch $new){throw 'Native test count or candidate SHA mismatch'}
$proof=Get-Content "$q\native-biome-visual-proof.txt" -Raw
foreach($line in @('source_actual_normal_biome=true','same_tick_same_geometry=true','source_visual_pixels_changed=true','probe_rebuilds=1')){if(!$proof.Contains($line)){throw "Source biome visual proof missing $line"}}
if(Test-Path 'qa\rollback-123dev'){throw 'Rollback exists'}
New-Item -ItemType Directory -Path 'qa\rollback-123dev'|Out-Null;Copy-Item -LiteralPath $exe -Destination 'qa\rollback-123dev\xyocraft2641.exe';if((Get-FileHash 'qa\rollback-123dev\xyocraft2641.exe').Hash -ne $old){throw 'Rollback failed'}
$contract=Get-Content 'xyolauncher-native.json' -Raw|ConvertFrom-Json
$record=[ordered]@{checkpoint='12.3-dev';verifiedExeSha256=$new;nativeTests=95;sourceBiomeProfiles=68;sourceCameras=100;sourceGaussianSamples=21600;sourceNativeBiomeSamples=21600;sourceCombinedBiomeDayWeatherSamples=3000;sourcePartialLerpSamples=15000;sourceMaxError=0;originalCameraProbeTickCache=$true;actualNormalBiomeSkyFog=$true;actualSameTickGeometryUnchanged=$true;runtimeProof=$proof;notComplete=@('Final source AtmosphericFogEnvironment/FogRenderer color and distance uniforms, water/lava/darkness fog, complete source camera tick timing','clouds, original improved transparency/OIT, original full graphics and gameplay')}
$contract|Add-Member -NotePropertyName sourceBiomeVisualAttributes -NotePropertyValue $record;Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical promotion failed'};$contract|ConvertTo-Json -Depth 60|Set-Content 'xyolauncher-native.json' -Encoding utf8
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '12.3-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git snapshot failed'};$new
