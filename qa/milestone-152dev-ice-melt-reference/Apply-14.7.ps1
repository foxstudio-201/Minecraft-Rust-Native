$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-152dev-ice-melt-reference';$prior='qa\milestone-151dev-freeze-worldgen-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceFreezeGeneration.checkpoint -ne '14.6-dev' -or $contract.sourceFreezeGeneration.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '14.6 canonical required'}
if((Get-Content "$q\private-ice-random-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-ice-random-full-stdout.log" -Raw) -notmatch '167 passed; 0 failed' -or (Get-Content "$q\private-ice-random-focused-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Private pointed source/gameplay proof incomplete'}
$files=@('ice_block.rs','lightblocks.rs','main.rs','world.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private lichen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
$backup="$q\active-before-ice-random";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}








