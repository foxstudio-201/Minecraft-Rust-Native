$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
$r='D:\dev\26.4.1 Rust';$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-489dev-azalea-leaves-after-portrait-prestage"
if((Get-Content "$p\private-rebase-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Candidate not built'}
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-five-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-489dev-azalea-ground-item-focused'
if(Test-Path $q){$deadline=(Get-Date).AddMinutes(30);while(!(Test-Path "$p\early-exact-ground-receipt.json")){if((Get-Date)-gt$deadline){throw 'Early exact ground receipt timeout'};Start-Sleep 3};$receipt=gc "$p\early-exact-ground-receipt.json" -Raw|ConvertFrom-Json;$sha=(gc "$p\private-rebase-build-hash.txt" -Raw).Trim();$exe="D:\dev\26.4.1 Rust\target\azalea-leaves-after-portrait-private\release\xyocraft2641.exe";if($receipt.candidateSha256-ne$sha-or(Get-FileHash $exe).Hash-ne$sha-or$receipt.exit-ne0-or(Get-FileHash "$p\early-exact-ground-actual.log").Hash-ne$receipt.logSha256-or(gc "$p\early-exact-ground-actual-exit.txt" -Raw).Trim()-ne'0'-or(gc "$p\early-exact-ground-actual.log" -Raw)-notmatch$sha-or(gc "$q\ground-catalog-focused-pass.txt" -Raw).Trim()-ne'PASS'-or@(Get-ChildItem $q -Filter '*.bmp' -File).Count-ne6){throw 'Early exact ground actual FAILED or evidence mismatch'};Get-Content "$p\early-exact-ground-actual.log";"EARLY_EXACT_GROUND_ACTUAL_REUSED candidate=$sha elapsed=$($receipt.elapsed)";exit 0}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_GROUND_CATALOG_ONLY_QA='1';$env:XYO_GROUND_AZALEA_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\azalea-leaves-after-portrait-private\release\xyocraft2641.exe";$sha=(gc "$p\private-rebase-build-hash.txt" -Raw).Trim();if((Get-FileHash $exe).Hash -ne $sha){throw 'Exact ground candidate changed'};$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(7200000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
Get-Content "$q\ground-catalog-focused-pass.txt";Get-Content "$q\native-ground-catalog-actual-proof.txt";(Get-FileHash $exe).Hash


















