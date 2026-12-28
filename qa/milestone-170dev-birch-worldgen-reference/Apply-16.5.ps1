$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-170dev-birch-worldgen-reference';$prior='qa\milestone-169dev-fallen-birch-reference';$dataRef='qa\milestone-167dev-birch-tree-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceFallenBirchFeature.checkpoint -ne '16.4-dev' -or $contract.sourceFallenBirchFeature.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '16.4 canonical required'}
if((Get-Content "$q\private-birch-worldgen-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-birch-worldgen-full-stdout.log" -Raw) -notmatch '234 passed; 0 failed' -or (Get-Content "$q\private-birch-worldgen-focused-exit.txt" -Raw).Trim() -ne 'PASS' -or (Get-Content "$q\private-birch-worldgen-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Private natural birch source/live proof incomplete'}
$files=@('birch_tree.rs','oak_tree.rs','grass_gen.rs','worldgen.rs','world.rs','main.rs');$added=@()
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private fallen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f") -or (Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
foreach($f in $added){if(!(Test-Path "$q\dry-run\src\$f") -or (Test-Path "src\$f")){throw "Unexpected source $f"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='3F9E878ED2A0718F4A82CE30B29E18498C5828FD10D1EB6C3D9B2AAA380B4A7F';old='3F9E878ED2A0718F4A82CE30B29E18498C5828FD10D1EB6C3D9B2AAA380B4A7F'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='8D0C2DBEE304F077ADD594DEDCC0E1381AD62D5BC30DAB40CAA025C11428090A';old='8D0C2DBEE304F077ADD594DEDCC0E1381AD62D5BC30DAB40CAA025C11428090A'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='8208BA0FD34B4382441BE0565C12AE72CD780D5D5B25755F19E69F3BEDC69B82';old='8208BA0FD34B4382441BE0565C12AE72CD780D5D5B25755F19E69F3BEDC69B82'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='19EACC54C18EB585B74F9A28FAE2B5AC63A392D64629841860F33B7561A71D0B';old='19EACC54C18EB585B74F9A28FAE2B5AC63A392D64629841860F33B7561A71D0B'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='2C459905BDEBA75FF3BBA388392611208FA1DB2A83CFB66EF61B4D41C2804938';old='2C459905BDEBA75FF3BBA388392611208FA1DB2A83CFB66EF61B4D41C2804938'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='A0E66B16FF232FB7B05B79D455430481FE1C3631934B67B8A23873518F048E83';old='A0E66B16FF232FB7B05B79D455430481FE1C3631934B67B8A23873518F048E83'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='3C7A801587F3E4E10409BE94E8B8E3861617BE91E6A10F2EE5EA8DCB04122EFE';old='3C7A801587F3E4E10409BE94E8B8E3861617BE91E6A10F2EE5EA8DCB04122EFE'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='A38B5CC9CD7C29276B35CC47074E3B1416B3797CA95781E9C91E3DABBF42D5D0';old='A38B5CC9CD7C29276B35CC47074E3B1416B3797CA95781E9C91E3DABBF42D5D0'}
)
foreach($e in $entries){$src="$dataRef\$($e.path)";$dst="target\stage-04\release\source-data\$($e.file)";if((Get-FileHash $src).Hash -ne $e.hash){throw "Source metadata mismatch $src"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Baseline metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected baseline $dst"}}
$backup="$q\active-before-birch-worldgen";if(Test-Path $backup){throw 'Backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force};foreach($f in $added){Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f"}
foreach($e in $entries){$dst="target\stage-04\release\source-data\$($e.file)";if($e.old){$bak="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bak) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bak};Copy-Item -LiteralPath "$dataRef\$($e.path)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw 'Applied metadata hash mismatch'}}



