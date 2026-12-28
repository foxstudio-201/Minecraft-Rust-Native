$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-161dev-fancy-oak-reference';$prior='qa\milestone-160dev-oak-tree-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceOakLeafLifecycle.checkpoint -ne '15.5-dev' -or $contract.sourceOakLeafLifecycle.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '15.5 canonical required'}
if((Get-Content "$q\private-fancy-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-fancy-full-stdout.log" -Raw) -notmatch '193 passed; 0 failed' -or (Get-Content "$q\private-fancy-focused-exit.txt" -Raw).Trim() -ne 'PASS' -or (Get-Content "$q\private-dual-leaf-exit.txt" -Raw).Trim() -ne '0'){throw 'Private fancy and exact source dual path proof incomplete'}
$files=@('main.rs','oak_tree.rs','world.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private fancy format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f") -or (Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
$backup="$q\active-before-fancy-oak";if(Test-Path $backup){throw 'Backup already exists'};New-Item -ItemType Directory "$backup\src"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}