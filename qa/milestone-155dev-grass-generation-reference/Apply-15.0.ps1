$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-155dev-grass-generation-reference';$prior='qa\milestone-154dev-precipitation-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourcePrecipitationTick.checkpoint -ne '14.9-dev' -or $contract.sourcePrecipitationTick.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '14.9 canonical required'}
if((Get-Content "$q\private-grass-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-grass-full-stdout.log" -Raw) -notmatch '174 passed; 0 failed' -or (Get-Content "$q\private-grass-focused-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Private pointed source/gameplay proof incomplete'}
$files=@('grass_gen.rs','main.rs','world.rs','worldgen.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private lichen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -eq 'grass_gen.rs'){if(Test-Path "src\$f"){throw 'Precipitation module already exists'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
$backup="$q\active-before-grass-generation";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){if($f -ne 'grass_gen.rs'){Copy-Item "src\$f" "$backup\src\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}











