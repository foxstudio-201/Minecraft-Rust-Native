$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
$r='D:\dev\26.4.1 Rust';$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-494dev-lush-clay-natural-prestage"
if((Get-Content "$p\private-rebase-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Candidate not built'}
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-five-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-494dev-lush-clay-natural-focused'
if(Test-Path $q){throw 'Focused QA output already exists'}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_LUSH_CLAY_NATURAL_ONLY_QA='1';$env:XYO_LUSH_CLAY_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-230dev-lush-clay-worldgen-reference";$root=(Get-Location).Path;$exe="$root\target\lush-clay-natural-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
$names=@(Get-ChildItem $q -Filter "*.bmp" -File|% Name|Sort-Object);$required=@("native-startup-loading.bmp","native-lush-clay-big-natural.bmp","native-lush-clay-big-natural-reopened.bmp","native-lush-clay-small-natural.bmp","native-lush-clay-small-natural-reopened.bmp");$optional=@("native-lush-clay-big-inspection-lit.bmp","native-lush-clay-small-inspection-lit.bmp");if(@($required|Where-Object {$_ -notin $names}).Count-or@($names|Where-Object {$_ -notin ($required+$optional)}).Count-or(gc "$q\lush-clay-focused-pass.txt" -Raw).Trim()-ne"PASS"){throw "Exact natural source capture names incomplete"};$proof=gc "$q\native-lush-clay-natural-proof.txt" -Raw; if($proof-notmatch "scene=big.*visible_heads=1 stems=4.*full_column_projection_bounds=Some\("-or$proof-notmatch "head_top_source_rays=[234]"){throw "Actual complete Big column projection/source top rays proof missing"};gc "$q\native-lush-clay-natural-proof.txt";(Get-FileHash $exe).Hash














$expectedSha=(gc "$PSScriptRoot\private-rebase-build-hash.txt" -Raw).Trim();python "$root\tools\qa-preflight\Record-OutdoorReopenMetadata.py" --candidate $exe --expected-sha $expectedSha --source "$PSScriptRoot\native-run\src" --function natural_lush_clay_dripleaf_proof --focus "$root\$q" --pair big lush-clay-v37-big-natural-isolated.xyo native-lush-clay-big-natural.bmp native-lush-clay-big-natural-reopened.bmp --pair small lush-clay-v37-small-natural-isolated.xyo native-lush-clay-small-natural.bmp native-lush-clay-small-natural-reopened.bmp;if($LASTEXITCODE){throw 'Outdoor metadata source/save binding failed'}