$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-162dev-fallen-oak-reference';$prior='qa\milestone-161dev-fancy-oak-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceFancyOak.checkpoint -ne '15.6-dev' -or $contract.sourceFancyOak.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '15.6 canonical required'}
if((Get-Content "$q\private-fallen-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-fallen-full-stdout.log" -Raw) -notmatch '198 passed; 0 failed' -or (Get-Content "$q\private-fallen-focused-exit.txt" -Raw).Trim() -ne 'PASS' -or (Get-Content "$q\private-decorator-live-targeted-exit.txt" -Raw).Trim() -ne '0'){throw 'Private fallen source and live proof incomplete'}
$files=@('assets.rs','craft.rs','flat.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lightblocks.rs','main.rs','mining.rs','oak_tree.rs','palette.rs','precipitation_tick.rs','render.rs','tool.rs','weather.rs','world.rs');$added=@('decorators.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private fallen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f") -or (Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
foreach($f in $added){if(!(Test-Path "$q\dry-run\src\$f") -or (Test-Path "src\$f")){throw "Unexpected source $f"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='6470BC891EA86723FFCDBD60CFBD7537A166C13A9080DAE93C057119E5DDEBCB';old='29080B6A42906A4C063CDA77AF03363AD2A8A3A0C7F95C6FA0A2024EB90DD63E'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='B4376E88AF2E057C96A2988485F7810C8E33E98602BEDBE8D3495FB1C7DA8021';old='FB11A8D3E71472386D8087C657264EC15B5695AA7F5A50EAE41A23535BF0080A'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='063077D30D17117FDDBC9238071FFD51F894698B964858B08712BCD4C13779C7';old='CA3AE560C6F45E1F08D9A41AB9C17DA4BC0CEF50B6362B639FED2556C9AB98E3'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='EC5EA80B3B52E1798F82C9B49DB14A6D823874785165BAAC8DB475533C9F441C';old='A69591E833088B917974D34C0C96EBE13E71B7F90402EEC81A12281F0269B21A'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='1CBC86CC847DAA619C71B8B7C8285D639FF4137202BDCF856059A4F415EFF50A';old='CFABF9AB1CAC296BE325434C6DB7BCB2F9CFEE1556729501C9A8639E8BC5860D'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='D1F59DD300D1B72C509FCB44F845DC30609D0800E2D9F87736E6E7F4C0B4C97B';old='9FAD18676BE9F55754D6E1D08220735E74D0565B4BEC27D4A8322835AC5D9FC1'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='ECB172F19020FAFDEC8321EE3666AD1A1C21EB5E3D1B2C0F98ACC4A8D711E717';old='AC7E242C28F146BA83874CB1CCD93DD146C30CABCE425BF7FEEBBAE7AABB3179'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='6AC986A567C7E0BB6A01F7A3DCA9FCEB53E49A2651FC5F2073CE11003B8EB8FD';old=$null}
)
foreach($e in $entries){$src="$q\$($e.path)";$dst="target\stage-04\release\source-data\$($e.file)";if((Get-FileHash $src).Hash -ne $e.hash){throw "Source metadata mismatch $src"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Baseline metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected baseline $dst"}}
$backup="$q\active-before-fallen-oak";if(Test-Path $backup){throw 'Backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force};foreach($f in $added){Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f"}
foreach($e in $entries){$dst="target\stage-04\release\source-data\$($e.file)";if($e.old){$bak="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bak) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bak};Copy-Item -LiteralPath "$q\$($e.path)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw 'Applied metadata hash mismatch'}}