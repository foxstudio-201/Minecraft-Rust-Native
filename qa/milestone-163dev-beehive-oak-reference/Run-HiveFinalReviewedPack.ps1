$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
if((Get-FileHash $env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE).Hash -ne '868250F1626887394211E8AF016CA3CE66B993A3051A658F837DBC4C9EC3C6D3'){throw 'Original source mean oracle mismatch'}
$r='D:\dev\26.4.1 Rust';$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-163dev-beehive-oak-reference"
if((Get-Content "$p\private-final-reviewed-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Candidate not built'}
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle.log"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
if(Get-Process xyocraft2641 -ErrorAction SilentlyContinue){throw 'Other game active; do not overlap'}
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-163dev-hive-reviewed-pack-focused'
if(Test-Path $q){throw 'Focused QA output already exists'}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_HIVE_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\beehive-oak-visual-reviewed-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --resource-pack "D:\dev\26.4.1 Rust\qa\milestone-163dev-beehive-oak-reference\hive-opaque-pack-diagnostic\lower" --resource-pack "D:\dev\26.4.1 Rust\qa\milestone-163dev-beehive-oak-reference\hive-opaque-pack-diagnostic\upper" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(900000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
Get-Content "$q\hive-focused-pass.txt";Get-Content "$q\native-source-hive-proof.txt";(Get-FileHash $exe).Hash

























