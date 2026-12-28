$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-137dev-snowball-reference';$prior='qa\milestone-136dev-ice-neighbor-reference'
if((Get-Content "$prior\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Prior checkpoint not verified'}
$exe='target\release\xyocraft2641.exe';$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceIceNeighborLifecycle.checkpoint -ne '13.3-dev' -or $contract.sourceIceNeighborLifecycle.verifiedExeSha256 -ne (Get-FileHash $exe).Hash){throw 'Prior canonical missing'}
foreach($log in 'private-native-source-test4-exit.txt','private-live-check-exit.txt'){if((Get-Content "$q\$log" -Raw).Trim() -ne '0'){throw "Private proof $log missing"}}
foreach($f in 'world.rs','main.rs','flat.rs','render.rs','snowball.rs'){if(!(Test-Path -LiteralPath "$q\dry-run\src\$f")){throw "Staged file $f missing"}}
foreach($f in 'world.rs','main.rs','flat.rs','render.rs','snowball.rs'){Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}
cargo fmt;if($LASTEXITCODE){throw 'Format failed'}
