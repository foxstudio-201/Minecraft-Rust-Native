$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-165dev-oak-sapling-reference';$prior='qa\milestone-164dev-plains-tree-worldgen-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourcePlainsTreeWorldgen.checkpoint -ne '15.9-dev' -or $contract.sourcePlainsTreeWorldgen.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '15.9 canonical required'}
if((Get-Content "$q\private-sapling-full-v2-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-sapling-full-v2.log" -Raw) -notmatch '212 passed; 0 failed' -or (Get-Content "$q\private-sapling-focused-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Private sapling source and live proof incomplete'}
$files=@('assets.rs','craft.rs','decorators.rs','farm.rs','flat.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lightblocks.rs','main.rs','mining.rs','oak_tree.rs','palette.rs','precipitation_tick.rs','render.rs','tool.rs','weather.rs','world.rs');$added=@('oak_sapling.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private fallen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f") -or (Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
foreach($f in $added){if(!(Test-Path "$q\dry-run\src\$f") -or (Test-Path "src\$f")){throw "Unexpected source $f"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='01A83ED72E13F5117B6AA6F50D914F82C39B06A90AF6B9F18B022B046BA1B340';old='E026B9863CC1975E539A6BDE7EF0397031A07EF88FC3E7E9411889E3773DCFD5'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='67D699C67AE64E6610D7D128E00CCADC9A5D003D03890CF76E128DBBD559D8C4';old='40482084ABFF54C4D556B0408CA48A6B65360918B805FCB6A7B66FF12926E83B'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='CFB14F7409D02B94FAA886D86980B6FFDC0AF7058F564282E5E09C0659F4FCFC';old='881DAAF4DC3A537EAF8C203E3CFC66CFE2382878EFC3D7AFDF4C21AE62193FF3'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='9F3554218BAD253DDEAA80A8D50D5D63D92299CDC22A8C24A1919244251B2E40';old='6D5248FA94005468DD5F25837ACE652B160EABF5F552C8B788DB1A2635BDB419'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='1E30D489B5F1FDC234A76D77D9D30AC135EA4E91D44E05251B6E9E7BF1D0F8B3';old='BD159F7CC41D77FEFA1CB996A6889E97B5D468EE52345DDEA85535CAFDA17EAC'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='2626453C500D2D260DB43168FA1803B09CC6B9C6C6E85DB137F6687A0210EFB3';old='5FD0E48E33801D42E8823336C5D481DCB6140EB95EB176E2D58D53CFCE3B9244'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='36D60B778AA246F049E869A9AE129398488017E1A34C950AB349F3562980E7D3';old='1270903ABCEAEBEABB93E94B0476B171EDF4AAEAF57ACDA5D0C5F3628432DBA7'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='AAA8A125BA6E151D0F4C55A879ADBD49C1A615EA70FF34BC969704FC2826E04B';old='8EC32E6B172352E3DDBD4D333CBFCB1B9EC42100613AF7FED30E457843D5164E'}
)
foreach($e in $entries){$src="$q\$($e.path)";$dst="target\stage-04\release\source-data\$($e.file)";if((Get-FileHash $src).Hash -ne $e.hash){throw "Source metadata mismatch $src"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Baseline metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected baseline $dst"}}
$backup="$q\active-before-oak-sapling";if(Test-Path $backup){throw 'Backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force};foreach($f in $added){Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f"}
foreach($e in $entries){$dst="target\stage-04\release\source-data\$($e.file)";if($e.old){$bak="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bak) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bak};Copy-Item -LiteralPath "$q\$($e.path)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw 'Applied metadata hash mismatch'}}

