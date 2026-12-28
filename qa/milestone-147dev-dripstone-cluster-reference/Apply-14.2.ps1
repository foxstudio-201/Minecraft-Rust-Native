$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-147dev-dripstone-cluster-reference';$prior='qa\milestone-146dev-large-dripstone-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceLargeDripstoneGeneration.checkpoint -ne '14.1-dev' -or $contract.sourceLargeDripstoneGeneration.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '14.1 canonical required'}
if((Get-Content "$q\private-cluster-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-cluster-full-stdout.log" -Raw) -notmatch '154 passed; 0 failed' -or (Get-Content "$q\private-cluster-focused-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Private pointed source/gameplay proof incomplete'}
$files=@('main.rs','world.rs','worldgen.rs','dripstone_cluster.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private lichen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -eq 'dripstone_cluster.rs'){if(Test-Path "src\$f"){throw 'Lichen already installed'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
$backup="$q\active-before-cluster";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){if($f -ne 'dripstone_cluster.rs'){Copy-Item "src\$f" "$backup\src\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}



