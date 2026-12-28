param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Permanent stale promotion hold missing'}
$q='qa\milestone-324dev-player-gate-visual-proof'
$focus='qa\milestone-324dev-player-gate-visual-focused'
$light='qa\milestone-324dev-player-gate-visual-light-focused'
$extended='qa\milestone-324dev-player-gate-visual-extended-moody'
$exe='target\release\xyocraft2641.exe';$candidate='target\player-gate-visual-private\release\xyocraft2641.exe'
$new=(Get-FileHash $candidate).Hash;if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'focused','light','extended'){if((gc "$q\private-player-gate-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-player-gate-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
$full=gc "$q\private-player-gate-full.log" -Raw
if((gc "$q\private-player-gate-full-exit.txt" -Raw).Trim() -ne '0' -or $full -notmatch '270 passed; 0 failed' -or $full -notmatch 'source_player_gate_canonical_affected600_original_progress_exact=true' -or $full -notmatch 'source_player_gate_actual_client28_deterministic_drops10_random_loot_class18_wear28_exact=true'){throw 'Missing exact Player gate full regression'}
if((gc "$focus\player-gate-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Missing actual camera proof'}
$actual=gc "$focus\native-player-gate-proof.txt" -Raw
foreach($v in 'actual_source_normal_diagnostic_fixture=true','camera_live_light=true','noncube_crack_not_in_scope=true','kind=pointed actual_client_calls=46 wear=1','kind=tall actual_client_calls=1 wear=1','kind=fern actual_client_calls=1 wear=1','kind=large-fern actual_client_calls=1 wear=1','source_save_reopen=true actual_removed_states_and_tool_wear_and_drop_preserved=true'){if($actual -notmatch ([regex]::Escape($v))){throw "Missing actual $v"}}
foreach($n in 'native-player-gate-pointed-before.bmp','native-player-gate-pointed-after.bmp','native-player-gate-tall-before.bmp','native-player-gate-tall-after.bmp','native-player-gate-fern-before.bmp','native-player-gate-fern-after.bmp','native-player-gate-large-fern-before.bmp','native-player-gate-large-fern-after.bmp','native-player-gate-reopened.bmp'){if(!(Test-Path "$focus\$n")){throw "Missing actual $n"}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Light source proof missing'}
if(@(Get-ChildItem $extended -Filter '*.bmp' -File).Count -ne 127){throw 'Extended count missing'}
if(@(Get-Content "$q\player-gate-lossless-exports\rgb-proof.tsv").Count -ne 31){throw 'Lossless export proof missing'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '17.4.1-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Missing independent approval'}
$old='729B128F21F3D06D5AFBD7B0649C0D0E11EC3F6BF2648B356280F6D559ADA702';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceForestFlowerNaturalWorldgen.checkpoint -ne '17.4-dev' -or $contract.sourceForestFlowerNaturalWorldgen.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected predecessor'}
if($contract.PSObject.Properties.Name -contains 'sourcePlayerHarvestGate'){throw 'Already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
$entries=@()
$delta=Compare-Object (FileManifest 'target\release\source-data') (FileManifest 'target\player-gate-visual-private\release\source-data');if(@($delta).Count -ne 0){throw 'Unexpected metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-1741-player-gate-final';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='17.4.1-dev';verifiedExeSha256=$new;nativeTests=270;sourcePlayerGateProfiles=600;sourceActualPlayerBreaks=28;deterministicDrops=10;randomLootClass=18;wearMatches=28;runtimeProof=$actual;limitations=@('Player correct-for-drops gate for pointed dripstone, tall grass, fern and large fern; noncube crack rendering and shears special-case patch are separate, not part of this scope.')}
$contract|Add-Member -NotePropertyName sourcePlayerHarvestGate -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\native-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
Copy-Item -LiteralPath 'target\release\source-data' -Destination "$rb\source-data" -Recurse;$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};foreach($e in $entries){Copy-Item -LiteralPath "target\player-gate-visual-private\release\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force;if((Get-FileHash "target\release\source-data\$($e.file)").Hash -ne $e.hash){throw 'Metadata install mismatch'}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}
catch{foreach($e in $entries){Copy-Item -LiteralPath "$rb\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force};if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '17.4.1-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"


