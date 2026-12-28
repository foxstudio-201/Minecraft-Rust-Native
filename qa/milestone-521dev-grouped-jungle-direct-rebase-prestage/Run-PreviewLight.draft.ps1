$env:XYO_JUNGLE_LEAF_COLOR_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-jungle-leaf-colors.tsv";if((Get-FileHash $env:XYO_JUNGLE_LEAF_COLOR_REFERENCE).Hash-ne"341533795ECD4D2E74708C4DB3DC40B0E335CBB3B193358B9F6068D99B32C3E9"){throw "Original Jungle biome tint changed"}
$env:XYO_ACACIA_LEAF_COLOR_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-acacia-leaf-colors.tsv";if((Get-FileHash $env:XYO_ACACIA_LEAF_COLOR_REFERENCE).Hash-ne'03C2266FBC4236A7DCA61C2DDCED72E355D0F0DB6130409A9B9D423C9FB8B043'){throw "Original Acacia biome tint changed"}
$env:XYO_CACTUS_BIASED_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-cactus-biased-mip.tsv";if((Get-FileHash $env:XYO_CACTUS_BIASED_MIP_REFERENCE).Hash-ne'8F76DE4066CE3935BD196F079F2057B24BBA60D587D4E11C17624A713D48D5A6'){throw 'Original cactus biased mip oracle changed'}
$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
 $env:XYO_SOURCE_WEATHER_UNIFORMS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-weather-lightmap-uniforms.tsv"
$r='D:\dev\26.4.1 Rust'
$env:XYO_SOURCE_LIGHT_ROOM_REFERENCE="$r\qa\visual-source-leaf-audit\source-light-room-interior.tsv"
$env:XYO_SOURCE_ROOM_VERTICES="$r\qa\visual-source-leaf-audit\source-light-room-visible-vertices.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust'
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-seven-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
if(Get-Process xyocraft2641 -ErrorAction SilentlyContinue){throw 'Game active; do not overlap'}
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-521dev-manual-bucket-light-focused'
if(Test-Path $q){throw 'Focused QA output already exists'}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_LIGHT_VISUAL_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\grouped-jungle-direct-rebase-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
Get-Content "$q\light-visual-focused-pass.txt";Get-Content "$q\native-light-visual-proof.txt";(Get-FileHash $exe).Hash














































