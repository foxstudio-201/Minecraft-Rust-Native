$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-158dev-fern-reference';$prior='qa\milestone-157dev-tall-grass-generation-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceTallGrassGeneration.checkpoint -ne '15.2-dev' -or $contract.sourceTallGrassGeneration.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '15.2 canonical required'}
if((Get-Content "$q\private-fern-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-fern-full-stdout.log" -Raw) -notmatch '182 passed; 0 failed' -or (Get-Content "$q\private-fern-focused-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Private pointed source/gameplay proof incomplete'}
$files=@('assets.rs','craft.rs','flat.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lightblocks.rs','main.rs','mining.rs','palette.rs','precipitation_tick.rs','render.rs','fern.rs','tool.rs','weather.rs','world.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private lichen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -eq 'fern.rs'){if(Test-Path "src\$f"){throw 'Precipitation module already exists'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='29080B6A42906A4C063CDA77AF03363AD2A8A3A0C7F95C6FA0A2024EB90DD63E';old='10C52AFAFB07B77EF3D9694F4D1EAEF96E104B4A7471278065436D2CA63F6A37'}
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='FB11A8D3E71472386D8087C657264EC15B5695AA7F5A50EAE41A23535BF0080A';old='D8B0EC6039167FB4D5D7C8DC61072E380F85B42E1141293E66631CC0DCEEFCAA'}
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='CA3AE560C6F45E1F08D9A41AB9C17DA4BC0CEF50B6362B639FED2556C9AB98E3';old='9CD392A67C62A7FC2A9D5C1572D7787D7F333B563A42C0EF8A5B25D1624E30AD'}
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='A69591E833088B917974D34C0C96EBE13E71B7F90402EEC81A12281F0269B21A';old='A9A01DCE82D420C5FC3AB55415240208AAE02B49D77846F9123C17545F0153ED'}
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='CFABF9AB1CAC296BE325434C6DB7BCB2F9CFEE1556729501C9A8639E8BC5860D';old='E237EBFDA0813BD233AD8993A0E0E625932E291A6A4210ADB0655697143BD3A7'}
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='9FAD18676BE9F55754D6E1D08220735E74D0565B4BEC27D4A8322835AC5D9FC1';old='25990DCFFB09241DE3C15F013D5C5CAB898B042EFB7DB6EE1830DFECB80E9748'}
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='AC7E242C28F146BA83874CB1CCD93DD146C30CABCE425BF7FEEBBAE7AABB3179';old='E2EA2D52CB82BFE17860211F6E648DFF9EB4824DB5DD7A1308932CB5DC053AAD'}
)
foreach($e in $entries){$src="$q\$($e.path)";$dst="target\stage-04\release\source-data\$($e.file)";if((Get-FileHash $src).Hash -ne $e.hash -or (Get-FileHash $dst).Hash -ne $e.old){throw "Metadata source/baseline mismatch $($e.file)"}}
$backup="$q\active-before-fern";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){if($f -ne 'fern.rs'){Copy-Item "src\$f" "$backup\src\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}












foreach($e in $entries){$dst="target\stage-04\release\source-data\$($e.file)";$bak="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bak) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bak;Copy-Item -LiteralPath "$q\$($e.path)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Metadata apply mismatch $($e.file)"}}


