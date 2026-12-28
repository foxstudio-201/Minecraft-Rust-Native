$env:XYO_CACTUS_BIASED_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-cactus-biased-mip.tsv";if((Get-FileHash $env:XYO_CACTUS_BIASED_MIP_REFERENCE).Hash-ne'8F76DE4066CE3935BD196F079F2057B24BBA60D587D4E11C17624A713D48D5A6'){throw 'Original cactus biased mip oracle changed'}
$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
$r='D:\dev\26.4.1 Rust';$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-519dev-grouped-dry-vegetation-rebase-prestage"
if((Get-Content "$p\private-rebase-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Candidate not built'}
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-five-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-519dev-dry-vegetation-runtime-focused'
if(Test-Path $q){throw "Focused QA output already exists; preserve prior actual evidence"}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_SOURCE_DRY_PLANT_FLUID_WASH="$r\qa\visual-source-leaf-audit\source-dry-plant-fluid-wash.tsv";if((Get-FileHash -LiteralPath $env:XYO_SOURCE_DRY_PLANT_FLUID_WASH).Hash-ne'77B3716709F13D493DCDA3F2A04F8348724B1413B213FD185F81132E591D8A92'){throw 'Original dry water wash oracle changed'}
$env:XYO_DRY_VEGETATION_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\grouped-dry-vegetation-rebase-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$sha=(gc "$p\private-rebase-build-hash.txt" -Raw).Trim();if((Get-FileHash $exe).Hash-ne$sha){throw "Exact dry candidate changed"}
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
$names=@(Get-ChildItem $q -Filter "*.bmp" -File|% Name);$required=@("native-startup-loading.bmp","native-dry-vegetation-three-actual-placements.bmp","native-dry-vegetation-source-meal-spread-west.bmp","native-dry-vegetation-source-meal-reopened.bmp","native-dry-vegetation-one-valid-lateral-east-copy.bmp","native-dry-vegetation-roofed-short-before-copy.bmp","native-dry-vegetation-roofed-single-cell-tall-copy.bmp","native-dry-vegetation-actual-dead-bush-stick-drop.bmp","native-dry-vegetation-actual-tall-dry-grass-sheared.bmp","native-dry-vegetation-water-wash-before.bmp","native-dry-vegetation-water-wash-after.bmp");if(@(Compare-Object $names $required).Count-or(gc "$q\dry-vegetation-focused-pass.txt" -Raw).Trim()-ne"PASS"){throw "Exact actual dry vegetation proof incomplete"};if(!(Test-Path -LiteralPath "$q\native-dry-vegetation-water-wash-ledger.tsv" -PathType Leaf)-or(Get-Item -LiteralPath "$q\native-dry-vegetation-water-wash-ledger.tsv").Length-le0){throw "Actual dry water wash ledger missing"};gc "$q\native-dry-vegetation-water-wash-ledger.tsv";gc "$q\native-dry-vegetation-proof.txt";if((Get-FileHash $exe).Hash-ne$sha){throw "Exact runtime changed"};$sha
