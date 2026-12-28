$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
$r='D:\dev\26.4.1 Rust';$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-496dev-sugar-cane-natural-prestage"
if((Get-Content "$p\private-rebase-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Candidate not built'}
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-five-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-496dev-sugar-cane-natural-focused'
if(Test-Path $q){throw 'Focused QA output already exists'}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_SUGAR_CANE_NATURAL_ONLY_QA='1';$env:XYO_SUGAR_CANE_WORLDGEN_REFERENCE="D:\dev\26.4.1 Rust\qa\milestone-237dev-sugar-cane-worldgen-reference";$root=(Get-Location).Path;$exe="$root\target\sugar-cane-natural-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
$names=@(Get-ChildItem $q -Filter "*.bmp" -File|% Name|Sort-Object);$required=@("native-startup-loading.bmp","native-sugar-cane-natural.bmp","native-sugar-cane-natural-reopened.bmp");$optional=@();if(@($required|Where-Object {$_ -notin $names}).Count-or@($names|Where-Object {$_ -notin ($required+$optional)}).Count-or(gc "$q\sugar-cane-natural-focused-pass.txt" -Raw).Trim()-ne"PASS"){throw "Exact natural source capture names incomplete"};gc "$q\native-sugar-cane-natural-proof.txt";(Get-FileHash $exe).Hash














$expectedSha=(gc "$PSScriptRoot\private-rebase-build-hash.txt" -Raw).Trim();python "$root\tools\qa-preflight\Record-OutdoorReopenMetadata.py" --candidate $exe --expected-sha $expectedSha --source "$PSScriptRoot\native-run\src" --function natural_sugar_cane_proof --focus "$root\$q" --pair cane sugar-cane-v38-natural-isolated.xyo native-sugar-cane-natural.bmp native-sugar-cane-natural-reopened.bmp;if($LASTEXITCODE){throw 'Outdoor metadata source/save binding failed'}