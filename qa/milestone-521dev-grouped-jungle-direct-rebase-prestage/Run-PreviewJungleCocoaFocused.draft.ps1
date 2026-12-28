$env:XYO_JUNGLE_MEAL_ACTUAL_ORIGIN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage\jungle-mega-actual-origin-source\source-jungle-meal-two-origins.tsv";if((Get-FileHash -LiteralPath $env:XYO_JUNGLE_MEAL_ACTUAL_ORIGIN_REFERENCE).Hash-ne"14C67C467965F43EFF2C3ACDAFCCD4C980B321A66897BCE55F47FE6F12AAB925"){throw "Exact original translated Jungle meal fixture changed"}
$env:XYO_JUNGLE_LEAF_COLOR_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-jungle-leaf-colors.tsv";if((Get-FileHash $env:XYO_JUNGLE_LEAF_COLOR_REFERENCE).Hash-ne"341533795ECD4D2E74708C4DB3DC40B0E335CBB3B193358B9F6068D99B32C3E9"){throw "Original Jungle biome tint changed"}
$env:XYO_ACACIA_LEAF_COLOR_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-acacia-leaf-colors.tsv";$env:XYO_JUNGLE_SAPLING_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-295dev-jungle-sapling-reference";$env:XYO_ACACIA_SAPLING_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-272dev-acacia-sapling-reference";if((Get-FileHash $env:XYO_ACACIA_LEAF_COLOR_REFERENCE).Hash-ne'03C2266FBC4236A7DCA61C2DDCED72E355D0F0DB6130409A9B9D423C9FB8B043'){throw "Original Acacia biome tint changed"}
$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
$r='D:\dev\26.4.1 Rust';$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage"
if((Get-Content "$p\private-rebase-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Candidate not built'}
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-seven-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-521dev-jungle-cocoa-runtime-focused'
if(Test-Path $q){throw "Focused QA output already exists; preserve prior actual evidence"}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_JUNGLE_COCOA_RUNTIME_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\grouped-jungle-direct-rebase-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$sha=(gc "$p\private-rebase-build-hash.txt" -Raw).Trim();if((Get-FileHash $exe).Hash-ne$sha){throw "Exact acacia candidate changed"}
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
$names=@(Get-ChildItem $q -Filter "*.bmp" -File|% Name);$required=@("native-startup-loading.bmp","native-jungle-sapling-planted.bmp","native-jungle-single-grown.bmp","native-jungle-mega-blocked.bmp","native-jungle-mega-before.bmp","native-jungle-mega-grown.bmp","native-jungle-mega-reopened.bmp","native-cocoa-placed-age0.bmp","native-cocoa-grown-age2.bmp","native-cocoa-support-loss-beans.bmp");if(@(Compare-Object $required $names).Count){throw "Exact Jungle/Cocoa actual frame set differs"};if((gc "$q/jungle-cocoa-focused-pass.txt" -Raw).Trim()-ne'PASS'){throw "Acacia focused gate missing"};Get-Content "$q/native-jungle-cocoa-runtime-proof.txt";Get-FileHash $exe|% Hash

