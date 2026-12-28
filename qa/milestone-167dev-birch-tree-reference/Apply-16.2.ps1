$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-167dev-birch-tree-reference';$prior='qa\milestone-166dev-sapling-random-light-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceOakSaplingRandomLight.checkpoint -ne '16.1-dev' -or $contract.sourceOakSaplingRandomLight.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '16.1 canonical required'}
if((Get-Content "$q\private-birch-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-birch-full.log" -Raw) -notmatch '221 passed; 0 failed' -or (Get-Content "$q\private-birch-focused-exit.txt" -Raw).Trim() -ne 'PASS' -or (Get-Content "$q\private-birch-live-tests-v3-exit.txt" -Raw).Trim() -ne '0'){throw 'Private birch source/live proof incomplete'}
$files=@('assets.rs','craft.rs','decorators.rs','flat.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lightblocks.rs','main.rs','mining.rs','oak_leaves.rs','palette.rs','precipitation_tick.rs','render.rs','tool.rs','weather.rs','world.rs');$added=@('birch_tree.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private fallen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f") -or (Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
foreach($f in $added){if(!(Test-Path "$q\dry-run\src\$f") -or (Test-Path "src\$f")){throw "Unexpected source $f"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='3F9E878ED2A0718F4A82CE30B29E18498C5828FD10D1EB6C3D9B2AAA380B4A7F';old='01A83ED72E13F5117B6AA6F50D914F82C39B06A90AF6B9F18B022B046BA1B340'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='8D0C2DBEE304F077ADD594DEDCC0E1381AD62D5BC30DAB40CAA025C11428090A';old='67D699C67AE64E6610D7D128E00CCADC9A5D003D03890CF76E128DBBD559D8C4'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='8208BA0FD34B4382441BE0565C12AE72CD780D5D5B25755F19E69F3BEDC69B82';old='CFB14F7409D02B94FAA886D86980B6FFDC0AF7058F564282E5E09C0659F4FCFC'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='19EACC54C18EB585B74F9A28FAE2B5AC63A392D64629841860F33B7561A71D0B';old='9F3554218BAD253DDEAA80A8D50D5D63D92299CDC22A8C24A1919244251B2E40'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='2C459905BDEBA75FF3BBA388392611208FA1DB2A83CFB66EF61B4D41C2804938';old='1E30D489B5F1FDC234A76D77D9D30AC135EA4E91D44E05251B6E9E7BF1D0F8B3'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='A0E66B16FF232FB7B05B79D455430481FE1C3631934B67B8A23873518F048E83';old='2626453C500D2D260DB43168FA1803B09CC6B9C6C6E85DB137F6687A0210EFB3'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='3C7A801587F3E4E10409BE94E8B8E3861617BE91E6A10F2EE5EA8DCB04122EFE';old='36D60B778AA246F049E869A9AE129398488017E1A34C950AB349F3562980E7D3'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='A38B5CC9CD7C29276B35CC47074E3B1416B3797CA95781E9C91E3DABBF42D5D0';old='AAA8A125BA6E151D0F4C55A879ADBD49C1A615EA70FF34BC969704FC2826E04B'}
)
foreach($e in $entries){$src="$q\$($e.path)";$dst="target\stage-04\release\source-data\$($e.file)";if((Get-FileHash $src).Hash -ne $e.hash){throw "Source metadata mismatch $src"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Baseline metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected baseline $dst"}}
$backup="$q\active-before-birch-tree";if(Test-Path $backup){throw 'Backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force};foreach($f in $added){Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f"}
foreach($e in $entries){$dst="target\stage-04\release\source-data\$($e.file)";if($e.old){$bak="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bak) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bak};Copy-Item -LiteralPath "$q\$($e.path)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw 'Applied metadata hash mismatch'}}

