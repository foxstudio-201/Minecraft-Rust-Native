$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-122dev-ice-ore-live-final';$ref='qa\milestone-122dev-ice-cave-ore-reference'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full source GPU regression not passed'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe'
$old='2CDF07ECD532372D188E9C40BA664094BFF910515DA5C37768C61D404A8A7120';$new=(Get-FileHash $candidate).Hash
if((Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical file'}
$log=Get-Content "$ref\regression-final-stdout.log" -Raw
if($log -notmatch '90 passed; 0 failed' -or $log -notmatch $new){throw 'Native test count or candidate SHA mismatch'}
$proof=Get-Content "$q\native-ice-cave-ore-proof.txt" -Raw
foreach($line in @('source_ice_ore_stage=47','new_save_reopens=true','qa_light_lamp=true','source_ore_unchanged_by_lamp=true')){if(!$proof.Contains($line)){throw "Source ice cave proof missing $line"}}
if($proof -notmatch 'new_ore_replaces_packed_ice_calcite=[1-9][0-9]*'){throw 'No actual new ore in ice host'}
if(Test-Path 'qa\rollback-122dev'){throw 'Rollback exists'}
New-Item -ItemType Directory -Path 'qa\rollback-122dev'|Out-Null
Copy-Item -LiteralPath $exe -Destination 'qa\rollback-122dev\xyocraft2641.exe'
if((Get-FileHash 'qa\rollback-122dev\xyocraft2641.exe').Hash -ne $old){throw 'Rollback failed'}
$contract=Get-Content 'xyolauncher-native.json' -Raw|ConvertFrom-Json
$record=[ordered]@{checkpoint='12.2-dev';verifiedExeSha256=$new;nativeTests=90;normalDefaultGenerator='overworld_source_ice_ores_post_v12';sourceStage6FeatureProfiles=47;addedIceCaveProfiles=21;sourceForwardRng=552;sourceReverseRng=552;sourceForwardChangedCells=11544;sourceReverseChangedCells=11542;sourceOriginalOrderDifferences=50;sourceMismatches=0;roundtripDecorationBothOrders=$true;oldV11PolicyPreserved=$true;actualNormalIceCaveOre=$true;normalWorldSaveReopen=$true;runtimeProof=$proof;notComplete=@('Stage6 remaining disks, clay, magma, extra gold and emerald','later vegetation, springs, structures, dimensions, all GUI/mechanics and visual parity')}
$contract|Add-Member -NotePropertyName sourceIceCaveOreStage -NotePropertyValue $record
Copy-Item -LiteralPath $candidate -Destination $exe -Force
if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical promotion failed'}
$contract|ConvertTo-Json -Depth 60|Set-Content 'xyolauncher-native.json' -Encoding utf8
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '12.2-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git snapshot failed'}
$new
