$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-139dev-wide-native-id';$prior='qa\milestone-137dev-snowball-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceSnowballProjectile.checkpoint -ne '13.4-dev' -or $contract.sourceSnowballProjectile.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '13.4 canonical required'}
if((Get-Content "$q\private-full-unique-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-full-unique-stdout.log" -Raw) -notmatch '130 passed; 0 failed'){throw 'Wide private regression absent'}
$files=@('assets.rs','craft.rs','drops.rs','falling.rs','farm.rs','flat.rs','fluid.rs','furnace.rs','ice_decor.rs','ice_placement.rs','main.rs','mining.rs','ore_feature.rs','palette.rs','render.rs','snowball.rs','source_catalog.rs','springs.rs','tool.rs','travel.rs','underground.rs','world.rs','worldgen.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline formatting failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Wide baseline formatting failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -eq 'source_catalog.rs'){if(Test-Path "src\$f"){throw 'Source catalog already exists'};continue};if($f -eq 'ice_placement.rs'){if((Get-Content "src\$f" -Raw) -notmatch 'source_ice_neighbor_cross_chunk_light_when_supplied'){throw 'Current seam regression missing'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active prior source changed: $f; manual merge needed"}}
$origin="$q\source-native-state-ids.tsv";$hash='C7EAC9F74DE811CA8F01E9A8D5B46430EB74B616E3116FD087ACE19810FEFBF0';if((Get-FileHash $origin).Hash -ne $hash){throw 'Source registry metadata mismatch'}
$backup="$q\active-before-wide";if(Test-Path $backup){throw 'Wide staging backup exists'};New-Item -ItemType Directory $backup|Out-Null
foreach($f in $files){if($f -ne 'source_catalog.rs'){Copy-Item "src\$f" "$backup\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}
$d='target\stage-04\release\source-data\state-registry-2641';if(!(Test-Path $d)){New-Item -ItemType Directory $d|Out-Null};Copy-Item -LiteralPath $origin -Destination "$d\source-native-state-ids.tsv";if((Get-FileHash "$d\source-native-state-ids.tsv").Hash -ne $hash){throw 'Staging metadata mismatch'}
