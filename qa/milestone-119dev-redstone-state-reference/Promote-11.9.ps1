$ErrorActionPreference='Stop'
Set-Location 'D:\dev\26.4.1 Rust'
$qa='qa\milestone-119dev-redstone-live-final'
$ref='qa\milestone-119dev-redstone-state-reference'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'No fully verified checkpoint'}
$old='2A315714DE2151F10FD439952311C4A6A89B287E9AE11136C65BAF036F6810D1'
$exe='target\release\xyocraft2641.exe'
$candidate='target\stage-04\release\xyocraft2641.exe'
if((Get-FileHash $exe).Hash -ne $old){throw 'Canonical hash changed'}
$new=(Get-FileHash $candidate).Hash
if((Get-Content "$ref\regression-final-stdout.log" -Raw) -notmatch '81 passed; 0 failed'){throw 'Native regression missing'}
if((Get-Content "$ref\regression-final-stdout.log" -Raw) -notmatch $new){throw 'Regression hash differs from candidate'}
$proof=Get-Content "$qa\native-redstone-light-proof.txt" -Raw
foreach($line in @('source_profiles=297','source_vertical_world_height=384','source_world_min_y=-64','blocklight_before=0','redstone_emission=9','neighbor_blocklight=8','source_incremental_equals_full=true','source_lit_save_reopen=true')){if(!$proof.Contains($line)){throw "Missing GPU proof $line"}}
foreach($dir in @('target\release\source-data\light-2641','target\stage-04\release\source-data\light-2641')){
  New-Item -ItemType Directory -Path $dir -Force|Out-Null
  foreach($f in @('states.tsv','ao-states.tsv')){Copy-Item -LiteralPath "qa\milestone-120dev-light-profiles-reference\$f" -Destination (Join-Path $dir $f)}
  if((Get-FileHash "$dir\states.tsv").Hash -ne 'C7109B5D334491E9A9F3161A7AE969154C89550331D6C736595142A11A079FEB' -or (Get-FileHash "$dir\ao-states.tsv").Hash -ne '2A44391B33B25CD9E4F54AB2EE3B0F8847AD555EEB8421855F44FF8DDCC3E233'){throw 'Local reference cache hash mismatch'}
}
if(!(Test-Path 'qa\rollback-119dev')){
New-Item -ItemType Directory -Path 'qa\rollback-119dev' | Out-Null
Copy-Item -LiteralPath $exe -Destination 'qa\rollback-119dev\xyocraft2641.exe'}
if((Get-FileHash 'qa\rollback-119dev\xyocraft2641.exe').Hash -ne $old){throw 'Rollback failed'}
$contract=Get-Content 'xyolauncher-native.json' -Raw|ConvertFrom-Json
$record=[ordered]@{
 checkpoint='11.9-dev';verifiedExeSha256=$new;nativeTests=81;sourceTransitionRows=14;sourceRandomSaveSequences=2;sourceLightProfiles=297;sourceLightProfileNames=92;sourceLightProfileDirectionalPairs=529254;sourceNegativeVerticalLightSamples=1176;sourceMismatches=0;sourceWorldMinY=-64;sourceWorldHeight=384;redstoneEmission=9;neighborBlocklight=8;actualNormalEditedCave=$true;sourceGameplayTravelStep=$true;oldV8V9AdjacentCellsEach=98304;oldFluidReloadTicks=30;freshLatestChangedCells=4445;freshLatestNewOreStates=127;legacyGeneratorPreserved=$true;normalDefaultLighting=$false;notComplete=@('normal default dynamic source lighting and world clock','ore XP and redstone particles','complete original UI/graphics/gameplay')
}
$contract|Add-Member -NotePropertyName redstoneAndVerticalLighting -NotePropertyValue $record
Copy-Item -LiteralPath $candidate -Destination $exe -Force
if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical promotion failed'}
$contract|ConvertTo-Json -Depth 50|Set-Content 'xyolauncher-native.json' -Encoding utf8
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '11.9-dev' -VerifiedExeSha256 $new
if($LASTEXITCODE){throw 'Git snapshot failed'}
$new

