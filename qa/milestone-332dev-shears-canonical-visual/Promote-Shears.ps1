param([Parameter(Mandatory)][ValidatePattern("^[0-9A-Fa-f]{64}$")][string]$CandidateSha256)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';Set-Location $r
if(!(Test-Path 'qa\leaf-visual-audit-hold.json')){throw 'Permanent stale promotion hold missing'}
$q='qa\milestone-332dev-shears-canonical-visual'
$focus='qa\milestone-332dev-shears-canonical-visual-focused'
$light='qa\milestone-332dev-shears-canonical-visual-light-focused'
$extended='qa\milestone-332dev-shears-canonical-visual-extended-moody'
$exe='target\release\xyocraft2641.exe';$candidate='target\shears-canonical-visual-private\release\xyocraft2641.exe'
$new=(Get-FileHash $candidate).Hash;if($new -ne $CandidateSha256){throw 'Candidate changed'}
foreach($phase in 'focused','light','extended'){if((gc "$q\private-shears-$phase-actual-exit.txt" -Raw).Trim() -ne '0' -or (gc "$q\private-shears-$phase-actual.log" -Raw) -notmatch $new){throw "Missing exact candidate $phase"}}
$full=gc "$q\private-shears-full.log" -Raw
if((gc "$q\private-shears-full-exit.txt" -Raw).Trim() -ne '0' -or $full -notmatch '271 passed; 0 failed' -or $full -notmatch 'source_shears_canonical_profiles8_actual20_exact_drops16_random_class4_wear20=true' -or $full -notmatch 'source_player_gate_actual_client28_deterministic_drops10_random_loot_class18_wear28_exact=true'){throw 'Missing exact shears and inherited gate full regression'}
if((gc "$focus\shears-canonical-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Missing actual camera proof'}
$actual=gc "$focus\native-shears-proof.txt" -Raw
foreach($v in 'normal_source_world=true','actual_client_calls=true','kind=iron-wrong-tool calls=302 wear=1 drop=None','kind=diamond-wrong-tool calls=302 wear=1 drop=None','kind=deepslate-diamond-wrong-tool calls=451 wear=1 drop=None','kind=grass calls=1 wear=1 drop=Some(21)','kind=diamond-correct-control calls=16 wear=1 drop=Some(225)','source_save_reopen=true'){if($actual -notmatch ([regex]::Escape($v))){throw "Missing actual $v"}}
foreach($n in 'native-shears-iron-wrong-tool-before.bmp','native-shears-iron-wrong-tool-after.bmp','native-shears-diamond-wrong-tool-before.bmp','native-shears-diamond-wrong-tool-after.bmp','native-shears-deepslate-diamond-wrong-tool-before.bmp','native-shears-deepslate-diamond-wrong-tool-after.bmp','native-shears-grass-before.bmp','native-shears-grass-after.bmp','native-shears-reopened.bmp'){if(!(Test-Path "$focus\$n")){throw "Missing actual $n"}}
if((gc "$light\stderr.log" -Raw) -notmatch 'source_java_weather_uniforms_exact=48'){throw 'Light source proof missing'}
if(@(Get-ChildItem $extended -Filter '*.bmp' -File).Count -ne 127){throw 'Extended count missing'}
if(@(Get-Content "$q\shears-lossless-exports\rgb-proof.tsv").Count -ne 37){throw 'Lossless export proof missing'}
& pwsh -NoProfile -File tools\visual-qa\Assert-ReviewedCheckpoint.ps1 -Checkpoint '17.4.2-dev' -CandidateSha256 $new;if($LASTEXITCODE){throw 'Missing independent approval'}
$old='3DF7C85EE343336918CA20A57AB6EC40A760DDA9B57C7C9D351729FADBEEFAB8';$contract=gc xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourcePlayerHarvestGate.checkpoint -ne '17.4.1-dev' -or $contract.sourcePlayerHarvestGate.verifiedExeSha256 -ne $old -or (Get-FileHash $exe).Hash -ne $old){throw 'Unexpected predecessor'}
if($contract.PSObject.Properties.Name -contains 'sourceShearsHarvestCorrectness'){throw 'Already recorded'}
function FileManifest([string]$dir){$p=(Resolve-Path -LiteralPath $dir).Path;@(Get-ChildItem -LiteralPath $p -Recurse -File|%{"$($_.FullName.Substring($p.Length+1))|$((Get-FileHash -LiteralPath $_.FullName).Hash)"}|Sort-Object)}
$entries=@()
$delta=Compare-Object (FileManifest 'target\release\source-data') (FileManifest 'target\shears-canonical-visual-private\release\source-data');if(@($delta).Count -ne 0){throw 'Unexpected metadata delta'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical currently running'}}
$rollback='qa\rollback-1742-shears-final';if(Test-Path $rollback){throw 'Rollback exists'};New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$record=[ordered]@{checkpoint='17.4.2-dev';verifiedExeSha256=$new;nativeTests=271;sourceProfiles=8;sourceActualBreaks=20;deterministicDrops=16;randomLootClass=4;wearMatches=20;runtimeProof=$actual;limitations=@('Shears wrong-tool mining and no-drop behavior on three ores, self-drop of short grass, and iron pick control; wear1 per source. Noncube crack and plant offset remain separate.')}
$contract|Add-Member -NotePropertyName sourceShearsHarvestCorrectness -NotePropertyValue $record
$src=Join-Path $r 'src';$final=Join-Path $r "$q\native-run\src";$rb=(Resolve-Path -LiteralPath $rollback).Path;foreach($p in $src,$final,$rb){if(!([IO.Path]::GetFullPath($p)).StartsWith($r+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unsafe source path'}}
if((Resolve-Path -LiteralPath $src).Path -ne $src -or (Resolve-Path -LiteralPath $final).Path -ne $final){throw 'Source path not exact'}
Copy-Item -LiteralPath 'target\release\source-data' -Destination "$rb\source-data" -Recurse;$oldSrc=FileManifest $src;$newSrc=FileManifest $final;$oldSrc|Set-Content "$rollback\prior-source-sha.txt";$newSrc|Set-Content "$rollback\new-source-sha.txt"
try{Move-Item -LiteralPath $src -Destination "$rb\prior-src";if(Compare-Object $oldSrc (FileManifest "$rb\prior-src")){throw 'Prior source mismatch'};Copy-Item -LiteralPath $final -Destination $src -Recurse;if(Compare-Object $newSrc (FileManifest $src)){throw 'Source install mismatch'};foreach($e in $entries){Copy-Item -LiteralPath "target\shears-canonical-visual-private\release\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force;if((Get-FileHash "target\release\source-data\$($e.file)").Hash -ne $e.hash){throw 'Metadata install mismatch'}};Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'};$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8}
catch{foreach($e in $entries){Copy-Item -LiteralPath "$rb\source-data\$($e.file)" -Destination "target\release\source-data\$($e.file)" -Force};if(Test-Path "$rb\prior-src"){if(Test-Path $src){Move-Item -LiteralPath $src -Destination "$rb\failed-src"};Move-Item -LiteralPath "$rb\prior-src" -Destination $src};Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '17.4.2-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"


