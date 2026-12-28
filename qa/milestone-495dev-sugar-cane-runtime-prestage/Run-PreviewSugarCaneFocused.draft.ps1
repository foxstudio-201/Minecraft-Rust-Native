$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
$r='D:\dev\26.4.1 Rust';$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-495dev-sugar-cane-runtime-prestage"
if((Get-Content "$p\private-rebase-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Candidate not built'}
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-five-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-495dev-sugar-cane-runtime-focused'
if(Test-Path $q){throw "Focused QA output already exists; preserve prior actual evidence"}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_SUGAR_CANE_ONLY_QA='1';$env:XYO_SUGAR_CANE_PENDING_REFERENCE="$r\qa\visual-source-leaf-audit\source-sugar-cane-pending.tsv";$env:XYO_SUGAR_CANE_DROP_REFERENCE="$r\qa\visual-source-leaf-audit\source-sugar-cane-drop.tsv";$root=(Get-Location).Path;$exe="$root\target\sugar-cane-runtime-rebase-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$sha=(gc "$p\private-rebase-build-hash.txt" -Raw).Trim();if((Get-FileHash $exe).Hash-ne$sha){throw "Exact dripleaf candidate changed"}
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
$names=@(Get-ChildItem $q -Filter "*.bmp" -File|% Name);$required=@("native-startup-loading.bmp","native-sugar-cane-placed.bmp","native-sugar-cane-water-only.bmp","native-sugar-cane-pending.bmp","native-sugar-cane-pending-reopened.bmp","native-sugar-cane-restored-before-check.bmp","native-sugar-cane-tick1.bmp","native-sugar-cane-tick3.bmp","native-sugar-cane-resolved-reopened.bmp");if(@(Compare-Object $names $required).Count-or(gc "$q\sugar-cane-focused-pass.txt" -Raw).Trim()-ne"PASS"-or@(gc "$q\native-sugar-cane-trace.tsv").Count-ne6){throw "Exact actual sugar cane proof incomplete"};gc "$q\native-sugar-cane-proof.txt";if((Get-FileHash $exe).Hash-ne$sha){throw "Exact runtime changed"};$sha














