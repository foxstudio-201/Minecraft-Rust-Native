$env:XYO_JUNGLE_LEAF_COLOR_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-jungle-leaf-colors.tsv";if((Get-FileHash $env:XYO_JUNGLE_LEAF_COLOR_REFERENCE).Hash-ne"341533795ECD4D2E74708C4DB3DC40B0E335CBB3B193358B9F6068D99B32C3E9"){throw "Original Jungle biome tint changed"}
$env:XYO_ACACIA_LEAF_COLOR_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-acacia-leaf-colors.tsv";if((Get-FileHash $env:XYO_ACACIA_LEAF_COLOR_REFERENCE).Hash-ne'03C2266FBC4236A7DCA61C2DDCED72E355D0F0DB6130409A9B9D423C9FB8B043'){throw "Original Acacia biome tint changed"}
$env:XYO_CACTUS_BIASED_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-cactus-biased-mip.tsv";if((Get-FileHash $env:XYO_CACTUS_BIASED_MIP_REFERENCE).Hash-ne'8F76DE4066CE3935BD196F079F2057B24BBA60D587D4E11C17624A713D48D5A6'){throw 'Original cactus biased mip oracle changed'}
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
$q='qa\milestone-521dev-dry-vegetation-ground-item-focused'
if(Test-Path $q){throw 'Focused QA output already exists'}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_GROUND_CATALOG_ONLY_QA='1';$env:XYO_GROUND_DRY_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\grouped-jungle-direct-rebase-private\release\xyocraft2641.exe";$sha=(gc "$p\private-rebase-build-hash.txt" -Raw).Trim();if((Get-FileHash $exe).Hash -ne $sha){throw 'Exact ground candidate changed'};$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(7200000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
Get-Content "$q\ground-catalog-focused-pass.txt";Get-Content "$q\native-ground-catalog-actual-proof.txt";(Get-FileHash $exe).Hash




















$required=@("native-startup-loading.bmp","native-ground-item-2147483904-source-pose.bmp","native-ground-item-2147483904-baseline.bmp","native-ground-item-2147483904-ordinary-shadow.bmp","native-ground-item-2147483906-source-pose.bmp","native-ground-item-2147483906-baseline.bmp","native-ground-item-2147483907-source-pose.bmp","native-ground-item-2147483907-baseline.bmp");$actual=@(Get-ChildItem $q -Filter "*.bmp" -File|% Name);if(@(Compare-Object $required $actual).Count-or(gc "$q\ground-catalog-focused-pass.txt" -Raw).Trim()-ne"PASS"){throw "Exact dry ground capture set differs"};if((Get-FileHash $exe).Hash-ne$sha){throw "Exact runtime changed"}
