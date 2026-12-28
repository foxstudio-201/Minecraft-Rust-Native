$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
if((Get-Content 'qa\milestone-134dev-ice-decoration-reference\regression-final-exit.txt' -Raw).Trim() -ne 'PASS'){throw 'Prior checkpoint not verified'}
$exe='target\release\xyocraft2641.exe';$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceIceDecoration.checkpoint -ne '13.1-dev' -or $contract.sourceIceDecoration.verifiedExeSha256 -ne (Get-FileHash $exe).Hash){throw 'Prior canonical missing'}
$q='qa\milestone-135dev-ice-mining-reference'
$source="$q\source-placement-support.tsv";$target='target\stage-04\release\source-data\ice-decor-2641\source-placement-support.tsv'
if((Get-FileHash -LiteralPath $source).Hash -ne 'F2E8F087C7494A233E9E3395BAA311C370CA77054FBA9099493A688EBF64DA0F'){throw 'Source support hash mismatch'}
foreach($log in 'private-source-test1-exit.txt','private-actual-test1-exit.txt','private-live-check-exit.txt'){if((Get-Content "$q\$log" -Raw).Trim() -ne '0'){throw "Private proof $log missing"}}
$files=@('world.rs','flat.rs','drops.rs','craft.rs','tool.rs','mining.rs','render.rs','main.rs','ice_placement.rs')
foreach($f in $files){if(!(Test-Path -LiteralPath "$q\dry-run\src\$f")){throw "Staged file $f missing"}}
foreach($f in $files){Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}
Copy-Item -LiteralPath $source -Destination $target -Force
if((Get-FileHash -LiteralPath $target).Hash -ne (Get-FileHash -LiteralPath $source).Hash){throw 'Staged source hash mismatch'}
cargo fmt
if($LASTEXITCODE){throw 'Format failed'}
