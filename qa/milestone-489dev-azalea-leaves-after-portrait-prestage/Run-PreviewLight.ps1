$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
 $env:XYO_SOURCE_WEATHER_UNIFORMS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-weather-lightmap-uniforms.tsv"
$r='D:\dev\26.4.1 Rust'
$env:XYO_SOURCE_LIGHT_ROOM_REFERENCE="$r\qa\visual-source-leaf-audit\source-light-room-interior.tsv"
$env:XYO_SOURCE_ROOM_VERTICES="$r\qa\visual-source-leaf-audit\source-light-room-visible-vertices.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust'
$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-five-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
if(Get-Process xyocraft2641 -ErrorAction SilentlyContinue){throw 'Game active; do not overlap'}
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-489dev-azalea-runtime-light-focused'
if(Test-Path $q){$prestage='D:\dev\26.4.1 Rust\qa\milestone-489dev-azalea-leaves-after-portrait-prestage';$deadline=(Get-Date).AddMinutes(30);while(!(Test-Path "$prestage\early-exact-light-receipt.json")){if((Get-Date)-gt$deadline){throw 'Early exact light receipt timeout'};Start-Sleep 3};$receipt=gc "$prestage\early-exact-light-receipt.json" -Raw|ConvertFrom-Json;$sha=(gc "$prestage\private-rebase-build-hash.txt" -Raw).Trim();$exe="D:\dev\26.4.1 Rust\target\azalea-leaves-after-portrait-private\release\xyocraft2641.exe";if($receipt.candidateSha256-ne$sha-or(Get-FileHash $exe).Hash-ne$sha-or$receipt.exit-ne0-or(Get-FileHash "$prestage\early-exact-light-actual.log").Hash-ne$receipt.logSha256-or(gc "$prestage\early-exact-light-actual-exit.txt" -Raw).Trim()-ne'0'-or(gc "$prestage\early-exact-light-actual.log" -Raw)-notmatch$sha-or(gc "$q\light-visual-focused-pass.txt" -Raw).Trim()-ne'PASS'-or@(Get-ChildItem $q -Filter '*.bmp' -File).Count-ne21){throw 'Early exact light actual FAILED or evidence mismatch'};Get-Content "$prestage\early-exact-light-actual.log";"EARLY_EXACT_LIGHT_ACTUAL_REUSED candidate=$sha elapsed=$($receipt.elapsed)";exit 0}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_LIGHT_VISUAL_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\azalea-leaves-after-portrait-private\release\xyocraft2641.exe";$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
Get-Content "$q\light-visual-focused-pass.txt";Get-Content "$q\native-light-visual-proof.txt";(Get-FileHash $exe).Hash













































