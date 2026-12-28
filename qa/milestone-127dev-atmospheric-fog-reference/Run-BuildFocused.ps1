$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-127dev-atmospheric-fog-reference'
try {
 $env:XYO_ATMOSPHERIC_FOG_REFERENCE=(Resolve-Path $q).Path
 cargo test --offline --release --target-dir target\stage-04 atmosphere:: -- --nocapture
 if($LASTEXITCODE){throw 'Atmospheric source tests failed'}
 cargo build --offline --release --target-dir target\stage-04
 if($LASTEXITCODE){throw 'Focused native build failed'}
 & pwsh -NoProfile -File "$q\Run-AtmosphericFocused.ps1"
 if($LASTEXITCODE){throw 'Focused native GPU failed'}
 'PASS' | Set-Content "$q\focused-exit.txt"
}catch {$_|Out-String|Set-Content "$q\focused-exit.txt";exit 1}
