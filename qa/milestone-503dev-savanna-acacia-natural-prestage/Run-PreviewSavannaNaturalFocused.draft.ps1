$env:XYO_DRY_VEGETATION_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-264dev-dry-vegetation-worldgen-reference";
$env:XYO_CACTUS_BIASED_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-cactus-biased-mip.tsv";if((Get-FileHash $env:XYO_CACTUS_BIASED_MIP_REFERENCE).Hash-ne'8F76DE4066CE3935BD196F079F2057B24BBA60D587D4E11C17624A713D48D5A6'){throw 'Original cactus biased mip oracle changed'}
$env:XYO_CACTUS_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-247dev-cactus-worldgen-reference";
$env:XYO_CACTUS_FLOWER_RAY_DIR="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit";$env:XYO_CACTUS_FLOWER_RAY_REFERENCE="$env:XYO_CACTUS_FLOWER_RAY_DIR\source-cactus-flower-ray.tsv";if((Get-FileHash $env:XYO_CACTUS_FLOWER_RAY_REFERENCE).Hash-ne'FD66ECDF3E11EB02E563933F037D0A71F17F1292C02C0E42153C8063BD028C87'){throw "Original cactus flower ray oracle changed"}
$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
$r='D:\dev\26.4.1 Rust';$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-503dev-savanna-acacia-natural-prestage"
if((Get-Content "$p\private-rebase-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Candidate not built'}
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-five-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-503dev-savanna-acacia-natural-focused'
if(Test-Path $q){throw "Focused QA output already exists; preserve prior actual evidence"}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_NATURAL_SAVANNA_ONLY_QA='1';$env:XYO_SAVANNA_WORLDGEN_REFERENCE="$r\qa\milestone-277dev-savanna-worldgen-reference";$env:XYO_CACTUS_PLAYER_MOVE_REFERENCE="$r\qa\visual-source-leaf-audit\source-server-player-cactus-move.tsv";$env:XYO_CACTUS_ITEM_SERVER_TICK_REFERENCE="$r\qa\visual-source-leaf-audit\source-cactus-item-server-tick.tsv";$root=(Get-Location).Path;$exe="$root\target\savanna-acacia-natural-rebase-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$sha=(gc "$p\private-rebase-build-hash.txt" -Raw).Trim();if((Get-FileHash $exe).Hash-ne$sha){throw "Exact dripleaf candidate changed"}
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
$names=@(Get-ChildItem $q -Filter "*.bmp" -File|% Name);$required=@("native-startup-loading.bmp","native-savanna-natural-savanna.bmp","native-savanna-natural-savanna-reopened.bmp","native-savanna-natural-windswept.bmp","native-savanna-natural-windswept-reopened.bmp");if(@(Compare-Object $names $required).Count-or(gc "$q\natural-savanna-focused-pass.txt" -Raw).Trim()-ne"PASS"-or@(gc "$q\native-savanna-natural-proof.txt").Count-ne3){throw "Exact natural Savanna/windswept source actual proof incomplete"};gc "$q\native-savanna-natural-proof.txt";if((Get-FileHash $exe).Hash-ne$sha){throw "Exact runtime changed"};$sha
python "$root\tools\qa-preflight\Record-OutdoorReopenMetadataWithFluid.py" --fluid-phase-file native-savanna-natural-fluid-phase.tsv --candidate $exe --expected-sha $sha --source "$PSScriptRoot\native-run\src" --function natural_savanna_visual_proof --focus "$root\$q" --pair savanna savanna-v41-savanna-isolated.xyo native-savanna-natural-savanna.bmp native-savanna-natural-savanna-reopened.bmp --pair windswept savanna-v41-windswept-isolated.xyo native-savanna-natural-windswept.bmp native-savanna-natural-windswept-reopened.bmp;if($LASTEXITCODE){throw "Exact outdoor metadata source/save binding failed"}

