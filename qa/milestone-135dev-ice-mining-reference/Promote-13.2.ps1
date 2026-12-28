$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-135dev-ice-mining-reference';$prior='qa\milestone-134dev-ice-decoration-reference';$focus='qa\milestone-132dev-ice-mining-focused'
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression not verified'}
$exe='target\release\xyocraft2641.exe';$candidate='target\stage-04\release\xyocraft2641.exe';$old='210AFE1F606AC88F6A0D7039D89D23A03F2973B11E6D998A95C8D8B6C4C042E6';$new=(Get-FileHash $candidate).Hash
if((Get-FileHash $exe).Hash -ne $old){throw 'Unexpected canonical'}
$logs=@("$prior\continue-stdout.log");if(Test-Path "$q\regression-final-stdout.log"){$logs+=("$q\regression-final-stdout.log")}
$log=($logs|ForEach-Object {Get-Content $_ -Raw}) -join "`n"
if($log -notmatch '121 passed; 0 failed' -or $log -notmatch $new){throw 'Native test/candidate evidence missing'}
if((Get-Content "$focus\ice-mining-focused-pass.txt" -Raw).Trim() -ne 'PASS'){throw 'Actual ice mining QA missing'}
$actual=Get-Content "$focus\native-ice-shovel-proof.txt" -Raw
foreach($pattern in 'normal_source_world=true','actual_snow_layers=8','actual_crystal_place=true','actual_shovel_break=true','snowball_drop_count=8','durability=1','save_reopen=true'){if($actual -notmatch $pattern){throw "Missing $pattern"}}
$s=Get-Content "$q\private-source-test1.log" -Raw;$p=Get-Content "$q\private-actual-test1.log" -Raw
if($s -notmatch 'source_ice_shovel_cases=220 items=9 bars=4064 known_name_profiles=450' -or $s -notmatch 'source_ice_placement_cases=166 exact_context_and_state=true' -or $s -notmatch 'source_flat_mismatches=0' -or $p -notmatch 'source_ice_native_actual_layers=8 native_crystal_placement=true shovel_durability=true saved_item_drops=true'){throw 'Private source fixture missing'}
$rel='source-data\ice-decor-2641\source-placement-support.tsv';$src="target\stage-04\release\$rel";$dst="target\release\$rel";$data='F2E8F087C7494A233E9E3395BAA311C370CA77054FBA9099493A688EBF64DA0F'
if((Get-FileHash $src).Hash -ne $data){throw 'Staged profile mismatch'}
if(Test-Path $dst){throw 'Unexpected existing placement profile'}
foreach($p in Get-Process xyocraft2641 -EA SilentlyContinue){try{if($p.Path -eq (Resolve-Path $exe).Path){throw 'Canonical running'}}catch{if($_ -match 'Canonical running'){throw}}}
$rollback='qa\rollback-132dev';if(Test-Path $rollback){throw 'Rollback exists'}
New-Item -ItemType Directory $rollback|Out-Null;Copy-Item -LiteralPath $exe -Destination "$rollback\xyocraft2641.exe";Copy-Item -LiteralPath xyolauncher-native.json -Destination "$rollback\xyolauncher-native.json";if((Get-FileHash "$rollback\xyocraft2641.exe").Hash -ne $old){throw 'Rollback mismatch'}
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
$record=[ordered]@{checkpoint='13.2-dev';verifiedExeSha256=$new;nativeTests=121;sourceMiningCases=220;sourcePlacementCases=166;sourceDurabilityBarRows=4064;sourceSupportedNameToolProfiles=450;sourceItems=9;sourceFlatItems=8;sourceFlatEdgeCount=348;sourceFlatQuadCount=364;sourceFlatClusterOffsets=32;sourceSupportProfiles=321;runtimeProof=$actual;limitations=@('Shovel crafting only currently supported materials: wood, stone, iron, diamond; gold/netherite crafting paths not complete.','Snowball throwing, neighbor support updates, ice regular block and full vanilla parity not yet complete.')}
$contract|Add-Member -NotePropertyName sourceIceMiningPlacement -NotePropertyValue $record
try{Copy-Item -LiteralPath $src -Destination $dst;if((Get-FileHash $dst).Hash -ne $data){throw 'Installed profile mismatch'}
Copy-Item -LiteralPath $candidate -Destination $exe -Force;if((Get-FileHash $exe).Hash -ne $new){throw 'Canonical mismatch'}
$contract|ConvertTo-Json -Depth 60|Set-Content xyolauncher-native.json -Encoding utf8
}catch{Copy-Item -LiteralPath "$rollback\xyocraft2641.exe" -Destination $exe -Force;Copy-Item -LiteralPath "$rollback\xyolauncher-native.json" -Destination xyolauncher-native.json -Force;if(Test-Path -LiteralPath $dst){Remove-Item -LiteralPath $dst};throw}
& pwsh -NoProfile -File tools\git-checkpoint\Capture-VerifiedCheckpoint.ps1 -Checkpoint '13.2-dev' -VerifiedExeSha256 $new;if($LASTEXITCODE){throw 'Git capture failed'}
"CANONICAL $new"
