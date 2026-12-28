$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-156dev-tall-grass-reference';$prior='qa\milestone-155dev-grass-generation-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceGrassGeneration.checkpoint -ne '15.0-dev' -or $contract.sourceGrassGeneration.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '15.0 canonical required'}
if((Get-Content "$q\private-tall-grass-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-tall-grass-full-stdout.log" -Raw) -notmatch '176 passed; 0 failed' -or (Get-Content "$q\private-tall-grass-focused-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Private pointed source/gameplay proof incomplete'}
$files=@('assets.rs','craft.rs','flat.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lightblocks.rs','main.rs','mining.rs','palette.rs','precipitation_tick.rs','render.rs','tall_grass.rs','tool.rs','weather.rs','world.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private lichen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -eq 'tall_grass.rs'){if(Test-Path "src\$f"){throw 'Precipitation module already exists'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='10C52AFAFB07B77EF3D9694F4D1EAEF96E104B4A7471278065436D2CA63F6A37';old='832E7C41E191A8BE5BC69025D2D77E729E9FB8126EDBFAC19F7EEF975A720E36'}
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='D8B0EC6039167FB4D5D7C8DC61072E380F85B42E1141293E66631CC0DCEEFCAA';old='72F81462BFB4D14EB4353D2D8FEF021317CD3782F8020C6FED931C03A0B5EB3E'}
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='9CD392A67C62A7FC2A9D5C1572D7787D7F333B563A42C0EF8A5B25D1624E30AD';old='0EDD872FAC4DD1FFA5FB72CE1A4C2DCAA1EC42E11A11B54DF6C05AA3D225E490'}
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='A9A01DCE82D420C5FC3AB55415240208AAE02B49D77846F9123C17545F0153ED';old='86E36DDA6D7B2C6DAA2ACF09CE1D196176A5B30391F4BD379A39460C62515E05'}
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='E237EBFDA0813BD233AD8993A0E0E625932E291A6A4210ADB0655697143BD3A7';old='8E58EDE90005AB3BEC3D85A1A3301F2BD70EC52F13D7954DF86FC4065656FC28'}
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='25990DCFFB09241DE3C15F013D5C5CAB898B042EFB7DB6EE1830DFECB80E9748';old='1B3AD4D4FBBFE8C258DBAC2B24740F4FD6090B850BFC7289B2828042BADDAEE8'}
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='E2EA2D52CB82BFE17860211F6E648DFF9EB4824DB5DD7A1308932CB5DC053AAD';old='C4465871C006E049A1633C49865A16D404E5760962B4E3428C7E572AAAA19072'}
)
foreach($e in $entries){$src="$q\$($e.path)";$dst="target\stage-04\release\source-data\$($e.file)";if((Get-FileHash $src).Hash -ne $e.hash -or (Get-FileHash $dst).Hash -ne $e.old){throw "Metadata source/baseline mismatch $($e.file)"}}
$backup="$q\active-before-tall-grass";if(Test-Path $backup){throw 'Staging backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){if($f -ne 'tall_grass.rs'){Copy-Item "src\$f" "$backup\src\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}












foreach($e in $entries){$dst="target\stage-04\release\source-data\$($e.file)";$bak="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bak) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bak;Copy-Item -LiteralPath "$q\$($e.path)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw "Metadata apply mismatch $($e.file)"}}

