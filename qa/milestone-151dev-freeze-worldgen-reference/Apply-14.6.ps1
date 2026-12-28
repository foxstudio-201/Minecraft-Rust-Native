$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-151dev-freeze-worldgen-reference';$prior='qa\milestone-150dev-ice-block-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceIceBlock.checkpoint -ne '14.5-dev' -or $contract.sourceIceBlock.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '14.5 canonical required'}
if((Get-Content "$q\private-freeze-worldgen-full-v2-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-freeze-worldgen-full-v2-stdout.log" -Raw) -notmatch '165 passed; 0 failed' -or (Get-Content "$q\private-freeze-worldgen-focused-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Private pointed source/gameplay proof incomplete'}
$files=@('freeze_gen.rs','main.rs','world.rs','worldgen.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private lichen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -eq 'freeze_gen.rs'){if(Test-Path "src\$f"){throw 'Lichen already installed'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
$backup="$q\active-before-freeze-worldgen";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){if($f -ne 'freeze_gen.rs'){Copy-Item "src\$f" "$backup\src\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}







