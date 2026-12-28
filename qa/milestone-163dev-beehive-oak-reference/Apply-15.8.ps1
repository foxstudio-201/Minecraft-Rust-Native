$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-163dev-beehive-oak-reference';$prior='qa\milestone-162dev-fallen-oak-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceFallenOak.checkpoint -ne '15.7-dev' -or $contract.sourceFallenOak.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '15.7 canonical required'}
if((Get-Content "$q\private-hive-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-hive-full-stdout.log" -Raw) -notmatch '203 passed; 0 failed' -or (Get-Content "$q\private-hive-focused-exit.txt" -Raw).Trim() -ne 'PASS' -or (Get-Content "$q\private-hive-world-targeted-exit.txt" -Raw).Trim() -ne '0'){throw 'Private fallen source and live proof incomplete'}
$files=@('assets.rs','decorators.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs','lightblocks.rs','main.rs','oak_tree.rs','palette.rs','precipitation_tick.rs','weather.rs','world.rs');$added=@('hive.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private fallen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f") -or (Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
foreach($f in $added){if(!(Test-Path "$q\dry-run\src\$f") -or (Test-Path "src\$f")){throw "Unexpected source $f"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='E026B9863CC1975E539A6BDE7EF0397031A07EF88FC3E7E9411889E3773DCFD5';old='6470BC891EA86723FFCDBD60CFBD7537A166C13A9080DAE93C057119E5DDEBCB'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='40482084ABFF54C4D556B0408CA48A6B65360918B805FCB6A7B66FF12926E83B';old='B4376E88AF2E057C96A2988485F7810C8E33E98602BEDBE8D3495FB1C7DA8021'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='881DAAF4DC3A537EAF8C203E3CFC66CFE2382878EFC3D7AFDF4C21AE62193FF3';old='063077D30D17117FDDBC9238071FFD51F894698B964858B08712BCD4C13779C7'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='6D5248FA94005468DD5F25837ACE652B160EABF5F552C8B788DB1A2635BDB419';old='EC5EA80B3B52E1798F82C9B49DB14A6D823874785165BAAC8DB475533C9F441C'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='BD159F7CC41D77FEFA1CB996A6889E97B5D468EE52345DDEA85535CAFDA17EAC';old='1CBC86CC847DAA619C71B8B7C8285D639FF4137202BDCF856059A4F415EFF50A'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='5FD0E48E33801D42E8823336C5D481DCB6140EB95EB176E2D58D53CFCE3B9244';old='D1F59DD300D1B72C509FCB44F845DC30609D0800E2D9F87736E6E7F4C0B4C97B'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='1270903ABCEAEBEABB93E94B0476B171EDF4AAEAF57ACDA5D0C5F3628432DBA7';old='ECB172F19020FAFDEC8321EE3666AD1A1C21EB5E3D1B2C0F98ACC4A8D711E717'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='8EC32E6B172352E3DDBD4D333CBFCB1B9EC42100613AF7FED30E457843D5164E';old='6AC986A567C7E0BB6A01F7A3DCA9FCEB53E49A2651FC5F2073CE11003B8EB8FD'}
)
foreach($e in $entries){$src="$q\$($e.path)";$dst="target\stage-04\release\source-data\$($e.file)";if((Get-FileHash $src).Hash -ne $e.hash){throw "Source metadata mismatch $src"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Baseline metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected baseline $dst"}}
$backup="$q\active-before-beehive-oak";if(Test-Path $backup){throw 'Backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force};foreach($f in $added){Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f"}
foreach($e in $entries){$dst="target\stage-04\release\source-data\$($e.file)";if($e.old){$bak="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bak) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bak};Copy-Item -LiteralPath "$q\$($e.path)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw 'Applied metadata hash mismatch'}}
