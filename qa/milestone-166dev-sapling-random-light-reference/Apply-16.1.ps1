$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-166dev-sapling-random-light-reference';$prior='qa\milestone-165dev-oak-sapling-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceOakSaplingGrowth.checkpoint -ne '16.0-dev' -or $contract.sourceOakSaplingGrowth.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '16.0 canonical required'}
if((Get-Content "$q\private-sapling-random-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-sapling-random-full.log" -Raw) -notmatch '216 passed; 0 failed' -or (Get-Content "$q\private-sapling-random-focused-exit.txt" -Raw).Trim() -ne 'PASS' -or (Get-Content "$q\private-sapling-random-runtime-exit.txt" -Raw).Trim() -ne '0'){throw 'Private sapling random source/live proof incomplete'}
$files=@('environment.rs','lightblocks.rs','oak_sapling.rs','world.rs','main.rs');$added=@()
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private fallen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f") -or (Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
foreach($f in $added){if(!(Test-Path "$q\dry-run\src\$f") -or (Test-Path "src\$f")){throw "Unexpected source $f"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='01A83ED72E13F5117B6AA6F50D914F82C39B06A90AF6B9F18B022B046BA1B340';old='01A83ED72E13F5117B6AA6F50D914F82C39B06A90AF6B9F18B022B046BA1B340'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='67D699C67AE64E6610D7D128E00CCADC9A5D003D03890CF76E128DBBD559D8C4';old='67D699C67AE64E6610D7D128E00CCADC9A5D003D03890CF76E128DBBD559D8C4'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='CFB14F7409D02B94FAA886D86980B6FFDC0AF7058F564282E5E09C0659F4FCFC';old='CFB14F7409D02B94FAA886D86980B6FFDC0AF7058F564282E5E09C0659F4FCFC'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='9F3554218BAD253DDEAA80A8D50D5D63D92299CDC22A8C24A1919244251B2E40';old='9F3554218BAD253DDEAA80A8D50D5D63D92299CDC22A8C24A1919244251B2E40'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='1E30D489B5F1FDC234A76D77D9D30AC135EA4E91D44E05251B6E9E7BF1D0F8B3';old='1E30D489B5F1FDC234A76D77D9D30AC135EA4E91D44E05251B6E9E7BF1D0F8B3'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='2626453C500D2D260DB43168FA1803B09CC6B9C6C6E85DB137F6687A0210EFB3';old='2626453C500D2D260DB43168FA1803B09CC6B9C6C6E85DB137F6687A0210EFB3'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='36D60B778AA246F049E869A9AE129398488017E1A34C950AB349F3562980E7D3';old='36D60B778AA246F049E869A9AE129398488017E1A34C950AB349F3562980E7D3'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='AAA8A125BA6E151D0F4C55A879ADBD49C1A615EA70FF34BC969704FC2826E04B';old='AAA8A125BA6E151D0F4C55A879ADBD49C1A615EA70FF34BC969704FC2826E04B'}
)
foreach($e in $entries){$src="$prior\$($e.path)";$dst="target\stage-04\release\source-data\$($e.file)";if((Get-FileHash $src).Hash -ne $e.hash){throw "Source metadata mismatch $src"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Baseline metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected baseline $dst"}}
$backup="$q\active-before-sapling-random";if(Test-Path $backup){throw 'Backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force};foreach($f in $added){Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f"}
foreach($e in $entries){$dst="target\stage-04\release\source-data\$($e.file)";if($e.old){$bak="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bak) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bak};Copy-Item -LiteralPath "$prior\$($e.path)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw 'Applied metadata hash mismatch'}}

