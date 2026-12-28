$ErrorActionPreference='Stop'
Set-Location "$PSScriptRoot\native-run"
$env:CARGO_TARGET_DIR='D:\dev\26.4.1 Rust\target\bamboo-vegetation-direct-private'
$env:XYO_REFERENCE_JAR='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar'
$env:XYO_WIDE_ID_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-139dev-wide-native-id';
$env:XYO_FALLEN_OAK_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-162dev-fallen-oak-reference';
$env:XYO_JUNGLE_COCOA_PROFILE_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-303dev-bamboo-profiles-reference';
if((Get-FileHash "$env:XYO_JUNGLE_COCOA_PROFILE_REFERENCE\source-decorator-support.tsv").Hash -ne "6083B41CAFCE65074BB4D3784ACCC88A42CC41A79D83CDE03CF12D4DAB77EE1D"){throw "Wrong source support profile"}
$env:XYO_VINE_UP_DIRECTION_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-345dev-vine-up-direction-reference'
if((Get-Content "$env:XYO_VINE_UP_DIRECTION_REFERENCE\source-exit.txt" -Raw).Trim() -ne '0'){throw 'Original direct source failed'}
& cargo test --offline source_vine_up_feature_vs_update_when_supplied -- --nocapture *> "$PSScriptRoot\native-vine-up-direction.log"
$c=$LASTEXITCODE;$c|Set-Content "$PSScriptRoot\native-vine-up-direction-exit.txt";if($c){exit $c}
if((Get-Content "$PSScriptRoot\native-vine-up-direction.log" -Raw) -notmatch 'source_vine_up_placement_and_existing_update84_exact_direction_split=true'){1|Set-Content "$PSScriptRoot\native-vine-up-direction-exit.txt";throw 'Missing numeric proof'}