$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-142dev-lichen-interactions';$prior='qa\milestone-141dev-lichen-stage9'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceNaturalGlowLichen.checkpoint -ne '13.7-dev' -or $contract.sourceNaturalGlowLichen.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '13.7 canonical required'}
if((Get-Content "$q\private-lichen-interact-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-lichen-interact-full-stdout.log" -Raw) -notmatch '140 passed; 0 failed'){throw 'Private interaction proof incomplete'}
$files=@('craft.rs','flat.rs','fluid.rs','ice_placement.rs','lichen.rs','lichen_interactions.rs','main.rs','render.rs','world.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Prior baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Interaction format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -eq 'lichen_interactions.rs'){if(Test-Path "src\$f"){throw 'Interaction already present'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Source changed $f; merge required"}}
$backup="$q\active-before-interaction";if(Test-Path $backup){throw 'Backup exists'};New-Item -ItemType Directory $backup|Out-Null
foreach($f in $files){if($f -ne 'lichen_interactions.rs'){Copy-Item "src\$f" "$backup\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}
