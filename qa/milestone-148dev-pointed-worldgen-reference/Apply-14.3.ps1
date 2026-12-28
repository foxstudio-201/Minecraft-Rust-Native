$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-148dev-pointed-worldgen-reference';$prior='qa\milestone-147dev-dripstone-cluster-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceDripstoneClusterGeneration.checkpoint -ne '14.2-dev' -or $contract.sourceDripstoneClusterGeneration.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '14.2 canonical required'}
if((Get-Content "$q\private-pointed-gen-full-v2-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-pointed-gen-full-v2-stdout.log" -Raw) -notmatch '157 passed; 0 failed' -or (Get-Content "$q\private-pointed-gen-focused-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Private pointed source/gameplay proof incomplete'}
$files=@('main.rs','world.rs','worldgen.rs','dripstone_cluster.rs','pointed_gen.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private lichen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -eq 'pointed_gen.rs'){if(Test-Path "src\$f"){throw 'Lichen already installed'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
$backup="$q\active-before-pointed-gen";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){if($f -ne 'pointed_gen.rs'){Copy-Item "src\$f" "$backup\src\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}




$data="target\stage-04\release\source-data\pointed-gen-2641";if(Test-Path "$data\source-pointed-solid.tsv"){throw "Unexpected previous pointed data"};New-Item -ItemType Directory $data -Force|Out-Null;Copy-Item -LiteralPath "$q\source-pointed-solid.tsv" -Destination "$data\source-pointed-solid.tsv";if((Get-FileHash "$data\source-pointed-solid.tsv").Hash -ne "FD10667CA03FF5099A09FB17E2F793E7C955C8C1326345D533C0113E3EC336F1"){throw "Source profile mismatch"}

