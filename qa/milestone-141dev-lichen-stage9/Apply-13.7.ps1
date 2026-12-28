$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-141dev-lichen-stage9';$prior='qa\milestone-140dev-glow-lichen-reference'
$contract=Get-Content xyolauncher-native.json -Raw|ConvertFrom-Json
if($contract.sourceGlowLichenGameplay.checkpoint -ne '13.6-dev' -or $contract.sourceGlowLichenGameplay.verifiedExeSha256 -ne (Get-FileHash 'target\release\xyocraft2641.exe').Hash){throw '13.6 canonical required'}
if((Get-Content "$q\private-v16-full-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\private-v16-full-stdout.log" -Raw) -notmatch '137 passed; 0 failed'){throw 'Private v16 proof incomplete'}
$files=@('lichen.rs','lichen_gen.rs','main.rs','world.rs','worldgen.rs')
Push-Location "$prior\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Prior baseline format failed'}}finally{Pop-Location}
Push-Location "$q\dry-run";try{cargo fmt;if($LASTEXITCODE){throw 'Stage9 format failed'}}finally{Pop-Location}
foreach($f in $files){if(!(Test-Path "$q\dry-run\src\$f")){throw "Missing $f"};if($f -eq 'lichen_gen.rs'){if(Test-Path "src\$f"){throw 'Stage9 already present'};continue};if((Get-FileHash "src\$f").Hash -ne (Get-FileHash "$prior\dry-run\src\$f").Hash){throw "Source changed $f; merge required"}}
# Ensure the previous actual gameplay proof remains in the new source.
if((Get-Content "$q\dry-run\src\main.rs" -Raw) -notmatch 'fn lichen_world_proof\('){throw 'Previous focused proof missing'}
$backup="$q\active-before-stage9";if(Test-Path $backup){throw 'Backup exists'};New-Item -ItemType Directory $backup|Out-Null
foreach($f in $files){if($f -ne 'lichen_gen.rs'){Copy-Item "src\$f" "$backup\$f"};Copy-Item -LiteralPath "$q\dry-run\src\$f" -Destination "src\$f" -Force}
