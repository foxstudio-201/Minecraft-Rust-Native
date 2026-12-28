$ErrorActionPreference='Stop'
$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-162dev-fallen-oak-reference"
$deadline=(Get-Date).AddMinutes(10)
while(!(Test-Path "$p\private-visual-build-exit.txt")){if((Get-Date)-gt $deadline){throw 'Build timeout'};Start-Sleep 5}
if((Get-Content "$p\private-visual-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Build failed'}
$exe="$r\target\fallen-oak-visual-private\release\xyocraft2641.exe"
while(!(Test-Path "$p\private-visual-build-hash.txt")){if((Get-Date)-gt $deadline){throw 'Source data/hash timeout'};Start-Sleep 2}
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
if(Get-Process xyocraft2641 -ErrorAction SilentlyContinue){throw 'Other game process active, no GPU overlap'}
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-162dev-fallen-oak-visual-focused'
if(Test-Path $q){throw 'Focused QA output already exists'}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_FALLEN_OAK_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\fallen-oak-visual-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(900000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
Get-Content "$q\fallen-oak-focused-pass.txt";Get-Content "$q\native-fallen-oak-proof.txt";(Get-FileHash $exe).Hash


























