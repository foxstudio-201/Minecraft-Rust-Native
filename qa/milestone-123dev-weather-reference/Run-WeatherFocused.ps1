$ErrorActionPreference='Stop'
Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-121dev-weather-focused';New-Item -ItemType Directory -Path $q|Out-Null
Copy-Item -LiteralPath 'qa\milestone-121dev-weather-live-final\native-cave-overworld.xyo' -Destination "$q\native-cave-overworld.xyo"
$env:XYO_WEATHER_ONLY_QA='1'
$root=(Get-Location).Path;$exe="$root\target\stage-04\release\xyocraft2641.exe"
$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(240000)){throw 'Weather focused timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Weather focused exit $($p.ExitCode)"}
Get-Content "$q\weather-focused-pass.txt";Get-Content "$q\native-weather-runtime-proof.txt";Get-Content "$q\native-weather-old-save-proof.txt"
