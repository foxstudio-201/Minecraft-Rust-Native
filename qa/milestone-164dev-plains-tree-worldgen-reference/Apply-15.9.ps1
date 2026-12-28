$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-164dev-plains-tree-worldgen-reference';$prior='qa\milestone-163dev-beehive-oak-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceBeehiveOak.checkpoint -ne '15.8-dev' -or $contract.sourceBeehiveOak.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '15.8 canonical required'}
if((Get-Content "$q\private-plains-full-v2-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-plains-full-v2-stdout.log" -Raw) -notmatch '205 passed; 0 failed' -or (Get-Content "$q\private-plains-focused-exit.txt" -Raw).Trim() -ne 'PASS' -or (Get-Content "$q\private-plains-world-runtime-exit.txt" -Raw).Trim() -ne '0'){throw 'Private fallen source and live proof incomplete'}
$files=@('decorators.rs','grass_gen.rs','main.rs','oak_tree.rs','world.rs','worldgen.rs');$added=@()
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Previous baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Private fallen format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f") -or (Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Active source changed $f; merge required"}}
foreach($f in $added){if(!(Test-Path "$q\dry-run\src\$f") -or (Test-Path "src\$f")){throw "Unexpected source $f"}}
$entries=@(
@{file='light-2641\states.tsv';path='profiles\states.tsv';hash='E026B9863CC1975E539A6BDE7EF0397031A07EF88FC3E7E9411889E3773DCFD5';old='E026B9863CC1975E539A6BDE7EF0397031A07EF88FC3E7E9411889E3773DCFD5'},
@{file='light-2641\ao-states.tsv';path='profiles\ao-states.tsv';hash='40482084ABFF54C4D556B0408CA48A6B65360918B805FCB6A7B66FF12926E83B';old='40482084ABFF54C4D556B0408CA48A6B65360918B805FCB6A7B66FF12926E83B'},
@{file='weather-2641\source-weather-height-states.tsv';path='profiles\source-weather-height-states.tsv';hash='881DAAF4DC3A537EAF8C203E3CFC66CFE2382878EFC3D7AFDF4C21AE62193FF3';old='881DAAF4DC3A537EAF8C203E3CFC66CFE2382878EFC3D7AFDF4C21AE62193FF3'},
@{file='ice-decor-2641\source-ice-decor-shapes.tsv';path='source-ice-decor-shapes.tsv';hash='6D5248FA94005468DD5F25837ACE652B160EABF5F552C8B788DB1A2635BDB419';old='6D5248FA94005468DD5F25837ACE652B160EABF5F552C8B788DB1A2635BDB419'},
@{file='ice-decor-2641\source-placement-support.tsv';path='source-placement-support.tsv';hash='BD159F7CC41D77FEFA1CB996A6889E97B5D468EE52345DDEA85535CAFDA17EAC';old='BD159F7CC41D77FEFA1CB996A6889E97B5D468EE52345DDEA85535CAFDA17EAC'},
@{file='lichen-2641\source-lichen-tools.tsv';path='source-lichen-tools.tsv';hash='5FD0E48E33801D42E8823336C5D481DCB6140EB95EB176E2D58D53CFCE3B9244';old='5FD0E48E33801D42E8823336C5D481DCB6140EB95EB176E2D58D53CFCE3B9244'},
@{file='ice-block-2641\source-ice-block-profile.tsv';path='source-ice-block-profile.tsv';hash='1270903ABCEAEBEABB93E94B0476B171EDF4AAEAF57ACDA5D0C5F3628432DBA7';old='1270903ABCEAEBEABB93E94B0476B171EDF4AAEAF57ACDA5D0C5F3628432DBA7'},
@{file='source-decorator-support.tsv';path='source-decorator-support.tsv';hash='8EC32E6B172352E3DDBD4D333CBFCB1B9EC42100613AF7FED30E457843D5164E';old='8EC32E6B172352E3DDBD4D333CBFCB1B9EC42100613AF7FED30E457843D5164E'}
)
foreach($e in $entries){$src="$prior\$($e.path)";$dst="target\stage-04\release\source-data\$($e.file)";if((Get-FileHash $src).Hash -ne $e.hash){throw "Source metadata mismatch $src"};if($e.old){if((Get-FileHash $dst).Hash -ne $e.old){throw "Baseline metadata mismatch $dst"}}elseif(Test-Path $dst){throw "Unexpected baseline $dst"}}
$backup="$q\active-before-plains-tree";if(Test-Path $backup){throw 'Backup already exists'};New-Item -ItemType Directory "$backup\src","$backup\metadata"|Out-Null
foreach($f in $files){Copy-Item "src\$f" "$backup\src\$f";Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force};foreach($f in $added){Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f"}
foreach($e in $entries){$dst="target\stage-04\release\source-data\$($e.file)";if($e.old){$bak="$backup\metadata\$($e.file)";New-Item -ItemType Directory (Split-Path $bak) -Force|Out-Null;Copy-Item -LiteralPath $dst -Destination $bak};Copy-Item -LiteralPath "$prior\$($e.path)" -Destination $dst -Force;if((Get-FileHash $dst).Hash -ne $e.hash){throw 'Applied metadata hash mismatch'}}

