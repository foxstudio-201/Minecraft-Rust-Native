$ErrorActionPreference='Stop'
Set-Location "$PSScriptRoot\native-run"
$env:CARGO_TARGET_DIR='D:\dev\26.4.1 Rust\target\bamboo-vegetation-direct-private'
$env:XYO_REFERENCE_JAR='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar'
$env:XYO_WIDE_ID_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-139dev-wide-native-id';
$env:XYO_FALLEN_OAK_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-162dev-fallen-oak-reference';
$env:XYO_BAMBOO_VEGETATION_REFERENCE='D:\dev\26.4.1 Rust\qa\milestone-336dev-bamboo-vegetation-source-reference'
if((Get-Content "$env:XYO_BAMBOO_VEGETATION_REFERENCE\source-exit.txt" -Raw).Trim() -ne '0'){throw 'Original direct source failed'}
& cargo test --offline source_bamboo_vegetation_selector_when_supplied -- --nocapture *> "$PSScriptRoot\native-direct.log"
$c=$LASTEXITCODE;$c|Set-Content "$PSScriptRoot\native-direct-exit.txt";if($c){exit $c}
if((Get-Content "$PSScriptRoot\native-direct.log" -Raw) -notmatch 'source_bamboo_vegetation_direct256_changes38442_exact_rng=true'){1|Set-Content "$PSScriptRoot\native-direct-exit.txt";throw 'Missing numeric proof'}