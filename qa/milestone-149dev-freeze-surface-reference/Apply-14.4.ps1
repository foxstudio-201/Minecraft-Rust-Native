$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-149dev-freeze-surface-reference';$prior='qa\milestone-148dev-pointed-worldgen-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourcePointedDripstoneGeneration.checkpoint -ne '14.3-dev' -or $contract.sourcePointedDripstoneGeneration.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '14.3 canonical required'}
if((Get-Content "$q\private-snowy-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-snowy-full-stdout.log" -Raw) -notmatch '160 passed; 0 failed' -or (Get-Content "$q\private-snowy-focused-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Private pointed source/gameplay proof incomplete'}
$files=@('main.rs','world.rs','assets.rs','palette.rs','farm.rs','mining.rs','ice_decor.rs','freeze_surface.rs','snowy.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private lichen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -in 'freeze_surface.rs','snowy.rs'){if(Test-Path "src\$f"){throw 'Lichen already installed'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
$backup="$q\active-before-snowy";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){if($f -notin 'freeze_surface.rs','snowy.rs'){Copy-Item "src\$f" "$backup\src\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}






