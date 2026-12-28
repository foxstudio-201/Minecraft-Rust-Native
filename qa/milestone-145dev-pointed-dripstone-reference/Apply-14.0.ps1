$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-145dev-pointed-dripstone-reference';$prior='qa\milestone-143dev-dripstone-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceDripstoneBlock.checkpoint -ne '13.9-dev' -or $contract.sourceDripstoneBlock.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '13.9 canonical required'}
if((Get-Content "$q\private-pointed-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-pointed-full-stdout.log" -Raw) -notmatch '148 passed; 0 failed' -or (Get-Content "$q\private-pointed-focused-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Private pointed source/gameplay proof incomplete'}
$files=@('assets.rs','craft.rs','falling.rs','flat.rs','fluid.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lightblocks.rs','main.rs','mining.rs','palette.rs','pointed.rs','render.rs','tool.rs','weather.rs','world.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private lichen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -eq 'pointed.rs'){if(Test-Path "src\$f"){throw 'Lichen already installed'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
$backup="$q\active-before-pointed";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){if($f -ne 'pointed.rs'){Copy-Item "src\$f" "$backup\src\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}
$root='target\stage-04\release\source-data'
$entries=Get-Content "$q\14.0-input-metadata.json" -Raw|ConvertFrom-Json
foreach($e in $entries){if((Get-FileHash $e.source).Hash -ne $e.hash){throw "Reference mismatch $($e.file)"};$dst="$root\$($e.file)";if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Previous metadata mismatch $($e.file)"};$bk="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bk) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bk}else{if(Test-Path $dst){throw "Unexpected new lichen metadata exists $dst"}}}
foreach($e in $entries){$dst="$root\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath $e.source -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Staged metadata mismatch $($e.file)"}}
$entries|ConvertTo-Json -Depth 4|Set-Content "$q\14.0-metadata.json" -Encoding utf8



