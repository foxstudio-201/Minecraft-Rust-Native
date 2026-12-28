$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-129dev-oit-reference'
try {
 cargo build --offline --release --target-dir target\stage-04
 if($LASTEXITCODE){throw 'OIT focused native build failed'}
 & pwsh -NoProfile -File "$q\Run-OitFocused-Depth.ps1"
 if($LASTEXITCODE){throw 'Focused native OIT GPU failed'}
 'PASS' | Set-Content "$q\focused-depth-exit.txt"
}catch {$_|Out-String|Set-Content "$q\focused-depth-exit.txt";exit 1}

