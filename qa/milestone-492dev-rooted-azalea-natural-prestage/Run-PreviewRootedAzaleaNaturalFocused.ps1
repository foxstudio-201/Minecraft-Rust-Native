$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
$r='D:\dev\26.4.1 Rust';$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-492dev-rooted-azalea-natural-prestage"
if((Get-Content "$p\private-rebase-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Candidate not built'}
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-five-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-492dev-rooted-azalea-natural-focused'
if(Test-Path $q){throw 'Focused QA output already exists'}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_ROOTED_AZALEA_NATURAL_ONLY_QA='1';$env:XYO_ROOTED_AZALEA_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-218dev-rooted-azalea-worldgen-reference";$root=(Get-Location).Path;$exe="$root\target\rooted-azalea-natural-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
$names=@(Get-ChildItem $q -Filter '*.bmp' -File|% Name|Sort-Object);$required=@('native-startup-loading.bmp','native-rooted-azalea-root-natural.bmp','native-rooted-azalea-root-natural-reopened.bmp','native-rooted-azalea-surface-natural.bmp','native-rooted-azalea-surface-natural-reopened.bmp');$optional='native-rooted-azalea-root-inspection-lit.bmp';if(@($required|Where-Object {$_ -notin $names}).Count-or@($names|Where-Object {$_ -notin ($required+$optional)}).Count){throw 'Exact source natural capture names incomplete'};Get-Content "$q\rooted-azalea-focused-pass.txt";Get-Content "$q\native-rooted-azalea-natural-proof.txt";(Get-FileHash $exe).Hash












