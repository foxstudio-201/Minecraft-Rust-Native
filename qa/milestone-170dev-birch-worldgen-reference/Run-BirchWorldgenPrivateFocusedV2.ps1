$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
& pwsh -NoProfile -File "D:\dev\26.4.1 Rust\qa\milestone-170dev-birch-worldgen-reference\Run-BirchWorldgenBuild.ps1";if($LASTEXITCODE){throw "Wide-state build failed"};while(Get-Process xyocraft2641,AshenWilds,Elosium -EA 0){Start-Sleep 5};
$q='qa\milestone-170dev-birch-worldgen-private-focused-v2'
if(Test-Path $q){throw 'Focused QA output already exists'}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_BIRCH_WORLDGEN_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\birch-worldgen-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
& pwsh -NoProfile -File "$root\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase "16.5-private-focused-GPU";if($LASTEXITCODE){throw "Disk floor unmet"}
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(900000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
Get-Content "$q\birch-worldgen-focused-pass.txt";Get-Content "$q\native-birch-worldgen-proof.txt";(Get-FileHash $exe).Hash





