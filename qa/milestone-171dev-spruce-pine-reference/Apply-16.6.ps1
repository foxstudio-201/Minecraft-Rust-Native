$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-171dev-spruce-pine-reference';$prior='qa\milestone-170dev-birch-worldgen-reference';$dataRef=$q
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceBirchWorldgen.checkpoint -ne '16.5-dev' -or $contract.sourceBirchWorldgen.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '16.5 canonical required'}
if((Get-Content "$q\private-spruce-runtime-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-spruce-runtime-full-stdout.log" -Raw) -notmatch '238 passed; 0 failed' -or (Get-Content "$q\private-spruce-runtime-focused-gpu-exit.txt" -Raw).Trim() -ne 'PASS' -or (Get-Content "$q\private-spruce-runtime-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Private spruce source/live proof incomplete'}
$files=@('assets.rs','craft.rs','flat.rs','mining.rs','oak_leaves.rs','palette.rs','render.rs','tool.rs','world.rs','main.rs','decorators.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lightblocks.rs','precipitation_tick.rs','weather.rs');$added=@('spruce_tree.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\runtime-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private fallen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\runtime-run\src\$f") -or (Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
foreach($f in $added){if(!(Test-Path "$q\runtime-run\src\$f") -or (Test-Path "src\$f")){throw "Unexpected source $f"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='4841A379A673A36F6B79FF5C7D53F6446591FFB68CD54DAA2480519DCC9C9571';old='3F9E878ED2A0718F4A82CE30B29E18498C5828FD10D1EB6C3D9B2AAA380B4A7F'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='D5AA1DBF78D50F4EF925AA95441C9C30C1A3B0CD2C0C8C54C2704BEB7FA9B6BB';old='8D0C2DBEE304F077ADD594DEDCC0E1381AD62D5BC30DAB40CAA025C11428090A'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='01B51BA64AC1C8026AB7B2096DAB4445C14EAB34C7CCBD00C25BEAA1661D403B';old='8208BA0FD34B4382441BE0565C12AE72CD780D5D5B25755F19E69F3BEDC69B82'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='70BADF2676B5FE60F89EB118D33B176496006D3EB406FD4C5AE4433319A352D3';old='19EACC54C18EB585B74F9A28FAE2B5AC63A392D64629841860F33B7561A71D0B'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='97C6921E1F5097B5444EEF99AF56717DE24E81831CED807604EF745BCC52D0AC';old='2C459905BDEBA75FF3BBA388392611208FA1DB2A83CFB66EF61B4D41C2804938'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='B9B1134BC7200DD2BE02FE1C909024E5662F2F3760D30DAFCDE7D5FC3354DEE3';old='A0E66B16FF232FB7B05B79D455430481FE1C3631934B67B8A23873518F048E83'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='C5039E5483883FB87D05B380DF382155D4950D695CD870718CA971FAC627FA69';old='3C7A801587F3E4E10409BE94E8B8E3861617BE91E6A10F2EE5EA8DCB04122EFE'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='3DD408B00EEE453EE866F0EFFE4CD6D6B6FE7871D61FD57765E7129B9D162AC2';old='A38B5CC9CD7C29276B35CC47074E3B1416B3797CA95781E9C91E3DABBF42D5D0'}
)
foreach($e in $entries){$src="$dataRef\$($e.path)";$dst="target\stage-04\release\source-data\$($e.file)";if((Get-FileHash $src).Hash -ne $e.hash){throw "Source metadata mismatch $src"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Baseline metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected baseline $dst"}}
$backup="$q\active-before-spruce-pine";if(Test-Path $backup){throw 'Backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\runtime-run\src\$f" -Destination "src\$f" -Force};foreach($f in $added){Copy-Item -LiteralPath "$q\runtime-run\src\$f" -Destination "src\$f"}
foreach($e in $entries){$dst="target\stage-04\release\source-data\$($e.file)";if($e.old){$bak="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bak) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bak};Copy-Item -LiteralPath "$dataRef\$($e.path)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw 'Applied metadata hash mismatch'}}




