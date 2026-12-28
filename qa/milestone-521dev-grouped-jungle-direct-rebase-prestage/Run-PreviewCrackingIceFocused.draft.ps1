$env:XYO_JUNGLE_LEAF_COLOR_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-jungle-leaf-colors.tsv";if((Get-FileHash $env:XYO_JUNGLE_LEAF_COLOR_REFERENCE).Hash-ne"341533795ECD4D2E74708C4DB3DC40B0E335CBB3B193358B9F6068D99B32C3E9"){throw "Original Jungle biome tint changed"}
$env:XYO_ACACIA_LEAF_COLOR_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-acacia-leaf-colors.tsv";if((Get-FileHash $env:XYO_ACACIA_LEAF_COLOR_REFERENCE).Hash-ne'03C2266FBC4236A7DCA61C2DDCED72E355D0F0DB6130409A9B9D423C9FB8B043'){throw "Original Acacia biome tint changed"}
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
$q='qa\milestone-521dev-cracking-ice-runtime-focused'
if(Test-Path $q){throw "Focused QA output already exists; preserve prior actual evidence"}
New-Item -ItemType Directory -Path $q|Out-Null
$bridgeSource="$r\qa\visual-source-leaf-audit\source-ice-melt-fluid-bridge.tsv";$bridgeSourceSha='B45CC10A9A75AE209AEB8CDFBF67E02C427809A4FA31B51917692270E4145CD5';if((Get-FileHash -LiteralPath $bridgeSource).Hash-ne$bridgeSourceSha){throw 'Original actual melt bridge source identity changed'}
$manifest=gc -LiteralPath "$p\source-fixture-fluid-runtime.preview.json" -Raw|ConvertFrom-Json;$binding=@($manifest.directFixtures|? env -eq 'XYO_SOURCE_ICE_MELT_FLUID_BRIDGE');if($binding.Count-ne1-or$binding[0].sha256-ne$bridgeSourceSha-or(Join-Path $r $binding[0].relative)-ne$bridgeSource){throw 'Actual melt bridge manifest binding mismatch'};$env:XYO_SOURCE_ICE_MELT_FLUID_BRIDGE=$bridgeSource
"EXACT_ACTUAL_MELT_BRIDGE_SOURCE_BINDING_PASS sha=$bridgeSourceSha"
$env:XYO_CRACKING_ICE_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\grouped-jungle-direct-rebase-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$sha=(gc "$p\private-rebase-build-hash.txt" -Raw).Trim();if((Get-FileHash $exe).Hash-ne$sha){throw "Exact dripleaf candidate changed"}
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
$names=@(Get-ChildItem $q -Filter "*.bmp" -File|% Name);$required=@("native-startup-loading.bmp","native-cracking-ice-all-four-frosted-source-ages.bmp","native-cracking-ice-all-four-brittle-source-ages.bmp","native-cracking-ice-frosted-source-scheduled-age0-to1-copy.bmp","native-cracking-ice-actual-placement.bmp","native-cracking-ice-gui-atlas-empty-slot.bmp","native-cracking-ice-gui-atlas-actual-item.bmp","native-cracking-ice-contact-before.bmp","native-cracking-ice-contact-left-before-due.bmp","native-cracking-ice-contact-pending-reopened.bmp","native-cracking-ice-contact-due-cleared-unstepped-control.bmp","native-cracking-ice-terminal-before-contact.bmp","native-cracking-ice-terminal-real-step-air.bmp","native-cracking-ice-blue-horizontal-conversion-vertical-negative.bmp","native-cracking-ice-frosted-melt-age3-bright.bmp","native-cracking-ice-frosted-melt-source-water.bmp","native-cracking-ice-frosted-melt-first-cardinal-flow.bmp");if($names.Count-ne17-or$required.Count-ne17-or@($required|? {$_ -eq "native-startup-loading.bmp"}).Count-ne1-or@(Compare-Object $names $required).Count-or(gc "$q\cracking-ice-focused-pass.txt" -Raw).Trim()-ne"PASS"){throw "Exact actual cracking ice proof incomplete"};gc "$q\native-cracking-ice-proof.txt";gc "$q\native-frosted-scheduled-proof.txt";$bridge="$q\native-frosted-melt-bridge-proof.txt";if(!(Test-Path -LiteralPath $bridge -PathType Leaf)-or(gc -LiteralPath $bridge -Raw)-notmatch'actual_normal_frosted_melt_then_first_water_tick_exact=true'){throw 'Actual frosted melt/first fluid bridge proof missing'};gc -LiteralPath $bridge;if(!(Test-Path "$q\native-brittle-gui-atlas.rgba")-or(!(Test-Path "$q\native-brittle-gui-atlas.txt"))){throw "Actual source brittle GUI atlas witness missing"};gc "$q\native-brittle-gui-atlas.txt";if((Get-FileHash $exe).Hash-ne$sha){throw "Exact runtime changed"};$sha














