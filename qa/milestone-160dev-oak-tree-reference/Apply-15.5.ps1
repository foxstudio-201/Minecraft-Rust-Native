$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-160dev-oak-tree-reference';$prior='qa\milestone-159dev-fern-generation-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceFernGeneration.checkpoint -ne '15.4-dev' -or $contract.sourceFernGeneration.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '15.4 canonical required'}
if((Get-Content "$q\private-oak-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-oak-full-stdout.log" -Raw) -notmatch '191 passed; 0 failed' -or (Get-Content "$q\private-oak-focused-exit.txt" -Raw).Trim() -ne 'PASS' -or (Get-Content "$q\private-leaf-live-targeted-exit.txt" -Raw).Trim() -ne '0'){throw 'Private oak source/gameplay proof incomplete'}
$files=@('fluid.rs','main.rs','mining.rs','palette.rs','render.rs','tool.rs','world.rs');$added=@('oak_leaves.rs','oak_tree.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private oak format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f") -or (Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
foreach($f in $added){if(!(Test-Path "$q\dry-run\src\$f") -or (Test-Path "src\$f")){throw "Unexpected source $f"}}
$backup="$q\active-before-oak-leaf";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}
foreach($f in $added){Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f"}