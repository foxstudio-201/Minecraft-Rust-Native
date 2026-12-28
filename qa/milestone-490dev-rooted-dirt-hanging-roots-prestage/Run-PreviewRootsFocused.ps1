$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
$r='D:\dev\26.4.1 Rust';$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-490dev-rooted-dirt-hanging-roots-prestage"
if((Get-Content "$p\private-rebase-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Candidate not built'}
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-five-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-490dev-roots-runtime-focused'
if(Test-Path $q){$deadline=(Get-Date).AddMinutes(30);while(!(Test-Path "$p\early-exact-focus-receipt.json")){if((Get-Date)-gt$deadline){throw 'Early exact focused receipt timeout'};Start-Sleep 3};$receipt=gc "$p\early-exact-focus-receipt.json" -Raw|ConvertFrom-Json;$sha=(gc "$p\private-rebase-build-hash.txt" -Raw).Trim();$exe="D:\dev\26.4.1 Rust\target\rooted-dirt-hanging-roots-private\release\xyocraft2641.exe";if($receipt.candidateSha256-ne$sha-or(Get-FileHash $exe).Hash-ne$sha-or$receipt.exit-ne0-or(Get-FileHash "$p\early-exact-focus-actual.log").Hash-ne$receipt.logSha256-or(gc "$p\early-exact-focus-actual-exit.txt" -Raw).Trim()-ne'0'-or(gc "$p\early-exact-focus-actual.log" -Raw)-notmatch$sha-or@(Get-ChildItem $q -Filter '*.bmp' -File).Count-ne4-or(gc "$q\native-hanging-roots-proof.txt" -Raw)-notmatch 'blocked_no_overwrite_no_consumption_clear_retry=true'){throw 'Early exact focused actual FAILED or evidence mismatch'};Get-Content "$p\early-exact-focus-actual.log";"EARLY_EXACT_FOCUS_ACTUAL_REUSED candidate=$sha elapsed=$($receipt.elapsed)";exit 0}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_HANGING_ROOTS_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\rooted-dirt-hanging-roots-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
Get-Content "$q\hanging-roots-focused-pass.txt";Get-Content "$q\native-hanging-roots-proof.txt";(Get-FileHash $exe).Hash












