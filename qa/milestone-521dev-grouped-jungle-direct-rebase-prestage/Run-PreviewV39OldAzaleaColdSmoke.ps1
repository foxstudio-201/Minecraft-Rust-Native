$env:XYO_JUNGLE_LEAF_COLOR_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-jungle-leaf-colors.tsv";if((Get-FileHash $env:XYO_JUNGLE_LEAF_COLOR_REFERENCE).Hash-ne"341533795ECD4D2E74708C4DB3DC40B0E335CBB3B193358B9F6068D99B32C3E9"){throw "Original Jungle biome tint changed"}
$env:XYO_ACACIA_LEAF_COLOR_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-acacia-leaf-colors.tsv";if((Get-FileHash $env:XYO_ACACIA_LEAF_COLOR_REFERENCE).Hash-ne'03C2266FBC4236A7DCA61C2DDCED72E355D0F0DB6130409A9B9D423C9FB8B043'){throw "Original Acacia biome tint changed"}
$env:XYO_SOURCE_HIVE_MODELS="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-hive-model-texture.tsv"
$env:XYO_CACTUS_BIASED_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-cactus-biased-mip.tsv";
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE="D:\dev\26.4.1 Rust\qa\visual-source-leaf-audit\source-static-opaque-mean-mipmap-oracle.tsv"
$r='D:\dev\26.4.1 Rust';$env:XYO_ALL_CUTOUT_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-static-cutout-mipmap-oracle.tsv"
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$p="$r\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage"
if((Get-Content "$p\private-rebase-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Candidate not built'}
$accepted=Join-Path $r 'qa/milestone-518dev-grouped-cactus-ice-rebase-prestage/old-azalea-schema-reuse-approved.json';if((Get-FileHash $accepted).Hash-ne'E94548CDCC9CDC41CF56B980C48AACE60471E6CBAEAAC70DAD2727F372CEFDA4'){throw 'Accepted v81/v95 source schema proof changed'};$schema=Get-Content $accepted -Raw|ConvertFrom-Json;if((Get-FileHash $schema.oldSavePath).Hash-ne'4581BB1E2909ADE4148FF1EADBB465F164830AE4456EA269A3A7D0005A444B23'-or(Get-FileHash $schema.newSavePath).Hash-ne'AC8BAD69C3778ECE720357C66AA238012DC38AE303868DB008A2F39F9CFD6858'){throw 'Original v81/accepted v95 source saves changed'}

$env:XYO_LEAF_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-leaf-mipmap-oracle-seven-species.tsv"
$env:XYO_LEAF_COLOR_REFERENCE="$r\qa\milestone-176dev-leaf-visual-reference\source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE="$r\qa\visual-source-leaf-audit\source-decorator-mipmap-oracle.tsv"
$env:XYO_VINE_COLOR_REFERENCE="$r\qa\visual-source-leaf-audit\source-vine-color-oracle.tsv"
$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-521dev-v39-old-azalea-cold-smoke'
if(Test-Path $q){throw 'Focused QA output already exists'}
New-Item -ItemType Directory -Path $q|Out-Null
$env:XYO_AZALEA_SPECIES_ONLY_QA='1';$root=(Get-Location).Path;$exe="$root\target\grouped-jungle-direct-rebase-private\release\xyocraft2641.exe";$sha=(gc "$p\private-rebase-build-hash.txt" -Raw).Trim();if((Get-FileHash $exe).Hash-ne$sha){throw 'Exact azalea candidate changed'};$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets'
$a='--xyolauncher --world "'+"$root\$q\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+"$root\$q"+'" --native-biome-reference "'+"$root\qa\milestone-39dev-biome-reference"+'" --native-light-block-reference "'+"$root\qa\milestone-44dev-variant-reference\light"+'" --native-ao-reference "'+"$root\qa\milestone-44dev-variant-reference\ao"+'" --native-sky-reference "'+"$root\qa\milestone-18dev-reference"+'" --native-star-reference "'+"$root\qa\milestone-19dev-reference"+'"'
$p=Start-Process $exe -ArgumentList $a -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\stdout.log" -RedirectStandardError "$root\$q\stderr.log" -PassThru
if(!$p.WaitForExit(3600000)){throw 'Terrain game QA timeout'}
if($p.ExitCode){Get-Content "$q\stderr.log";if(Test-Path "$q\error.txt"){Get-Content "$q\error.txt"};throw "Terrain game QA exit $($p.ExitCode)"}
Get-Content "$q\azalea-species-focused-pass.txt";Get-Content "$q\native-five-leaf-species-proof.txt";if(@(Get-ChildItem $q -Filter '*.bmp' -File).Count-ne10-or@(gc "$q\native-azalea-actual-placement-shears.tsv").Count-ne2){throw 'Actual five species and genuine placement/shears evidence incomplete'};if((Get-FileHash "$q/five-leaf-species-isolated.xyo").Hash-ne'AC8BAD69C3778ECE720357C66AA238012DC38AE303868DB008A2F39F9CFD6858'){throw 'Original v35 fixture current v95 exact save changed; investigate'};(Get-FileHash $exe).Hash













