$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-136dev-ice-neighbor-reference';$prior='qa\milestone-135dev-ice-mining-reference'
if((Get-Content "$prior\regression-fixed2-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Prior checkpoint not verified'}
$exe='target\release\xyocraft2641.exe';$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceIceMiningPlacement.checkpoint -ne '13.2-dev' -or $contract.sourceIceMiningPlacement.verifiedExeSha256 -ne (Get-FileHash $exe).Hash){throw 'Prior canonical missing'}
foreach($log in 'private-source-test2-exit.txt','private-live-check-exit.txt'){if((Get-Content "$q\$log" -Raw).Trim() -ne '0'){throw "Private proof $log missing"}}
foreach($f in 'world.rs','main.rs','ice_placement.rs'){if(!(Test-Path -LiteralPath "$q\dry-run\src\$f")){throw "Staged file $f missing"}}
foreach($f in 'world.rs','main.rs','ice_placement.rs'){Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}
cargo fmt;if($LASTEXITCODE){throw 'Format failed'}
