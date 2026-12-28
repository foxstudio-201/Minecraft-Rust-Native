$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-143dev-dripstone-reference';$prior='qa\milestone-142dev-lichen-interactions'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceLichenInteractions.checkpoint -ne '13.8-dev' -or $contract.sourceLichenInteractions.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '13.8 canonical required'}
if((Get-Content "$q\private-dripstone-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-dripstone-full-stdout.log" -Raw) -notmatch '142 passed; 0 failed' -or (Get-Content "$q\private-wide-migration-v2-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-wide-migration-v2-stdout.log" -Raw) -notmatch 'old_unexplored_neighbor_cells=98304' -or (Get-Content "$q\private-wide-migration-v2-stdout.log" -Raw) -notmatch 'bit_widths=0..11'){throw 'Private dripstone/migration proof incomplete'}
$files=@('assets.rs','craft.rs','dripstone.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lichen_gen.rs','lightblocks.rs','main.rs','mining.rs','palette.rs','tool.rs','weather.rs','world.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private lichen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -eq 'dripstone.rs'){if(Test-Path "src\$f"){throw 'Lichen already installed'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
$backup="$q\active-before-dripstone";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){if($f -ne 'dripstone.rs'){Copy-Item "src\$f" "$backup\src\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}
$root='target\stage-04\release\source-data'
$entries=Get-Content "$q\13.9-input-metadata.json" -Raw|ConvertFrom-Json
foreach($e in $entries){if((Get-FileHash $e.source).Hash -ne $e.hash){throw "Reference mismatch $($e.file)"};$dst="$root\$($e.file)";if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Previous metadata mismatch $($e.file)"};$bk="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bk) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bk}else{if(Test-Path $dst){throw "Unexpected new lichen metadata exists $dst"}}}
foreach($e in $entries){$dst="$root\$($e.file)";New-Item -ItemType Directory (Split-Path $dst) -Force|Out-Null;Copy-Item -LiteralPath $e.source -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Staged metadata mismatch $($e.file)"}}
$entries|ConvertTo-Json -Depth 4|Set-Content "$q\13.9-metadata.json" -Encoding utf8


