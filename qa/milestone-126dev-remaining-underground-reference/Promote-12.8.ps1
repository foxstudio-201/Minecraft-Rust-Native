$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$ref='qa\milestone-126dev-remaining-underground-reference';$full='qa\milestone-128dev-underground-live-final';$focus='qa\milestone-128dev-underground-focused'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$old='A27F923D1C01A3FDC8C494616A5A434EE8529FC76C81A2A9714364235F8071F5';$new=(Get-FileHash $candidate).Hash
if((Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$log=Get-Content "$ref\regression-final-stdout.log" -Raw;if($log -notmatch '110 passed; 0 failed' -or $log -notmatch $new){throw 'Native test or SHA missing'}
if((Get-Content "$focus\underground-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual terrain inspection not verified'}
$actual=Get-Content "$focus\native-remaining-underground-proof.txt" -Raw;$sourceProof=Get-Content "$ref\native-seven-regions-post-test.log" -Raw
foreach($k in 'emerald','clay','magma'){if($actual -notmatch "$($k)_actual_source_pos=.*generated_target_unedited=true saved_reopened=true"){throw "Actual $k proof missing"}}
if(([regex]::Matches($sourceProof,'source_remaining_[\w-]+_(forward|reverse)_rng=')).Count -ne 14 -or $sourceProof -notmatch '1 passed; 0 failed'){throw '14 source terrain fixtures not verified'}
$files=@(@('light-2641\states.tsv','16A42C5AE03CE2A53A06D4727973A8300095AACB3E3F1A7CDC998D66DC5F14A1'),@('light-2641\ao-states.tsv','9DEFD7D945A9D70DC8BAD1AAE5FEA50DA9F44AB88D96EF645D77A091EA7CF42E'),@('weather-2641\source-weather-height-states.tsv','3B1BE73762D82E02C4D0080E4E2FBB733BFFFEE9F5494B2B923C3C053368D0B9'))
$oldExeDir='target\release';$stageDir='target\stage-04\release';$rollback='qa\rollback-128dev'
if(Test-Path $rollback){throw 'Rollback exists'}
# Refuse to touch a live main-game process; only staged hidden QA was authorized.
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical game still running'}}catch{if($_ -match 'Canonical game still running'){throw}}}
foreach($f in $files){if((Get-FileHash "$stageDir\source-data\$($f[0])").Hash -ne $f[1]){throw "Source metadata hash mismatch $($f[0])"}}
New-Item -ItemType Directory -Path "$rollback\source-data\light-2641","$rollback\source-data\weather-2641"|Out-Null
Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe"
if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback exe mismatch'}
foreach($f in $files){$path="$oldExeDir\source-data\$($f[0])";$bak="$rollback\source-data\$($f[0])";Copy-Item -LiteralPath $path -Destination $bak;if((Get-FileHash $path).Hash -ne (Get-FileHash $bak).Hash){throw 'Rollback data mismatch'}}
$contract=Get-Content 'xyolauncher-native.json' -Raw|ConvertFrom-Json
$matches=[regex]::Matches($sourceProof,'rng=(\d+) changed_cells=(\d+)');$rng=0;$changed=0;foreach($m in $matches){$rng+=[int]$m.Groups[1].Value;$changed+=[int]$m.Groups[2].Value}
$record=[ordered]@{checkpoint='12.8-dev';verifiedExeSha256=$new;nativeTests=110;stage6FeatureIndices=55;newStage6Features=@('underwater_magma','ore_clay','ore_gold_extra','disk_grass','disk_sand','disk_clay','disk_gravel','ore_emerald');sourceRegionOrderCases=14;sourceRngChecks=$rng;sourceChangedCells=$changed;sourcePostMarksPositivePerOrder=518;sourcePositivePostUnique=511;sourceFullBlockBiomePalette=$true;oldV12SaveBorderSimulation=$true;sourceNewGenerator='overworld_source_all_underground_v13';sourceBlockProfiles=301;sourceDirectionalPairs=543606;sourceMagmaAtlasAnimationFrames=3;sourceMagmaAtlasAnimationDuration=8;sourceMagmaAtlasAnimationCycle=24;actualTerrainProof=$actual;sourceTestProof=$sourceProof;notComplete=@('New four generated block types still need Survival mining/drop and item support, next checkpoint; magma hot-floor and bubble columns pending.','All non-stage6 decoration, structures, entities, complete vanilla rendering and GUI/features still incomplete.','Local 12.7 medium fog/tint patch deferred, not part of this checkpoint.')}
$contract|Add-Member -NotePropertyName sourceRemainingUndergroundFeatures -NotePropertyValue $record
try{
 foreach($f in $files){Copy-Item -LiteralPath "$stageDir\source-data\$($f[0])" -Destination "$oldExeDir\source-data\$($f[0])" -Force;if((Get-FileHash "$oldExeDir\source-data\$($f[0])").Hash -ne $f[1]){throw 'Installed state data mismatch'}}
 Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical hash mismatch'}
}catch{
 Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force
 foreach($f in $files){Copy-Item -LiteralPath "$rollback\source-data\$($f[0])" -Destination "$oldExeDir\source-data\$($f[0])" -Force}
 throw
}
$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '12.8-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git snapshot failed'}
"CANONICAL $new RNG $rng BLOCKS $changed"

