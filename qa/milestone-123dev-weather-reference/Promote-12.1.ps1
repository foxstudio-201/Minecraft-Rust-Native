$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-121dev-weather-live-verified';$ref='qa\milestone-123dev-weather-reference'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full source GPU regression not passed'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe'
$old='FA8D593033733CE9C41F77F1E2EF79822FB316A264947081F676CBD68E31ABA2'
$new=(Get-FileHash $candidate).Hash
if((Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical file'}
$log=Get-Content "$ref\regression-final-stdout.log" -Raw
if($log -notmatch '89 passed; 0 failed' -or $log -notmatch $new){throw 'Native test count or candidate SHA mismatch'}
$weather=Get-Content "$q\native-weather-runtime-proof.txt" -Raw
$cave=Get-Content "$q\native-weather-old-save-proof.txt" -Raw
foreach($line in @('source_motion_blocking_roof_one_column=true','source_biome_precipitation=true','same_tick_weather_environment_table=true','actual_weather_pixels_changed=true','weather_cached_fingerprint_equal=true','source_weather_save_reopen=true')){if(!$weather.Contains($line)){throw "Source weather proof missing $line"}}
foreach($line in @('old_generator=v7','mid_transition_save=true','original_prepare_on_reload=true','source_clock_and_rng_preserved=true','actual_cave_roof_columns=441','actual_precipitation_columns=0','same_tick_cave_pixels_unchanged=true')){if(!$cave.Contains($line)){throw "Source cave proof missing $line"}}
$dst='target\release\source-data\weather-2641';New-Item -ItemType Directory -Force -Path $dst|Out-Null
Copy-Item -LiteralPath "$ref\source-weather-height-states.tsv" -Destination "$dst\source-weather-height-states.tsv"
if((Get-FileHash "$dst\source-weather-height-states.tsv").Hash -ne 'FE2BC6DC07FACAA283103AFFD8C4842E5695A4B3C7D9D9C7DC9A66DFD1F14F75'){throw 'Source weather bound tags SHA mismatch'}
if(Test-Path 'qa\rollback-121dev'){throw 'Rollback exists'}
New-Item -ItemType Directory -Path 'qa\rollback-121dev'|Out-Null
Copy-Item -LiteralPath $exe -Destination 'qa\rollback-121dev\xyocraft2641.exe'
if((Get-FileHash 'qa\rollback-121dev\xyocraft2641.exe').Hash -ne $old){throw 'Rollback failed'}
$contract=Get-Content 'xyolauncher-native.json' -Raw|ConvertFrom-Json
$record=[ordered]@{checkpoint='12.1-dev';verifiedExeSha256=$new;nativeTests=89;sourceWeatherCases=144;sourceWeatherTicks=18432;sourceWeatherRngMatches=144;sourceWeatherMeshColumns=288;sourceWeatherMeshVertices=1152;sourceWeatherMeshRngMatches=288;sourceBiomePrecipitationRows=6528;sourceBiomes=68;sourceWeatherHeightProfiles=297;nativeWeatherHeightStates=157;actualRegistryTagsBound=$true;sourceReloadPreparations=4;sourceMismatches=0;normalDefaultWeather=$true;sourceNativeRainSnow=$true;oldCaveGeneratorV7=$true;oldCaveRoofColumns=441;midTransitionSaveReopen=$true;sameTickSkyTableAndPixels=$true;exactWeatherContextCache=$true;runtimeProof=$weather;notComplete=@('original RenderPearl/OIT compositor, precipitation particles, sounds, lightning','clouds, complete biome visual blending, global server RNG sequence and complete Vanilla gameplay/graphics','old native Normal save tested, actual Java upgraded Anvil world importer not complete')}
$contract|Add-Member -NotePropertyName sourceWeatherAndPrecipitation -NotePropertyValue $record
Copy-Item -LiteralPath $candidate -Destination $exe -Force
if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical promotion failed'}
$contract|ConvertTo-Json -Depth 60|Set-Content 'xyolauncher-native.json' -Encoding utf8
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '12.1-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git snapshot failed'}
$new

