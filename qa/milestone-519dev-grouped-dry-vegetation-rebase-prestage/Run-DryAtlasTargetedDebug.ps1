$ErrorActionPreference='Stop'
$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
if((Get-Content "$q/dry-atlas-debug-compile-exit.txt" -Raw).Trim() -ne '0'){throw 'Targeted debug compile incomplete'}
$meta=Get-Content "$q/candidate-installed-metadata.json" -Raw|ConvertFrom-Json
if((Get-FileHash "$q/candidate-installed-metadata.json").Hash-ne'FCF845C781A363A65D45B63CB6DF58555BC80641AA9D2C0DA17A7F7BBF8166E2'){throw 'Metadata map identity'}
$old=Get-Content "$r/qa/milestone-518dev-grouped-cactus-ice-rebase-prestage/source-fixture-fluid-runtime.preview.json" -Raw|ConvertFrom-Json
$artifact=@(Get-Content "$q/dry-atlas-debug-compile.jsonl"|ForEach-Object{try{$j=$_|ConvertFrom-Json -EA Stop;if($j.reason-eq'compiler-artifact'-and$j.executable-and$j.profile.test){$j}}catch{}})|Select-Object -Last 1
if(!$artifact -or !$artifact.executable){throw 'No exact actual test artifact'}
$stage="$q/debug-atlas-test";if(Test-Path $stage){throw 'Targeted debug stage already present'}
New-Item -ItemType Directory $stage|Out-Null
$exe="$stage/xyocraft2641-test.exe";Copy-Item -LiteralPath $artifact.executable -Destination $exe
$sha=(Get-FileHash $artifact.executable).Hash;if((Get-FileHash $exe).Hash-ne$sha){throw 'Exact debug test staging'}
$sd="$stage/source-data";New-Item -ItemType Directory $sd | Out-Null
foreach($e in $meta.candidateMetadata){$src=Join-Path "$q/installed-source-data-preview" $e.file;if((Get-FileHash $src).Hash-ne$e.sha256){throw "Metadata source $src"};$dst=Join-Path $sd $e.file;New-Item -ItemType Directory (Split-Path -Parent $dst) -Force|Out-Null;Copy-Item -LiteralPath $src -Destination $dst;if((Get-FileHash $dst).Hash-ne$e.sha256){throw "Metadata copy $dst"}}
function BindDir($e){$p=Join-Path $r $e.relative;foreach($f in $e.files){if((Get-FileHash (Join-Path $p $f.file)).Hash-ne$f.sha256){throw "Source env $($e.env) $($f.file)"}};[Environment]::SetEnvironmentVariable($e.env,$p,'Process')}
foreach($e in $old.envs){BindDir $e};foreach($e in $meta.envOverrides){BindDir $e}
function BindFile($e){$p=Join-Path $r $e.relative;if((Get-FileHash $p).Hash-ne$e.sha256){throw "Source file $p"};[Environment]::SetEnvironmentVariable($e.env,$p,'Process')}
foreach($e in $old.directFixtures){BindFile $e};foreach($e in $meta.directTestFixtureBindings){BindFile $e}
$a="$r/qa/visual-source-leaf-audit"
$env:XYO_REFERENCE_JAR='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar'
if((Get-FileHash $env:XYO_REFERENCE_JAR -Algorithm SHA1).Hash-ne$old.referenceSha1){throw 'Original JAR identity'}
$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE_LEGACY=Join-Path $a 'source-fluid-runtime-profile.tsv';$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE_LEGACY=Join-Path $a 'source-manual-bucket-profile.tsv'
$env:XYO_SOURCE_FLUID_BOUNDARY_SLICE=Join-Path $a 'source-fluid-boundary-slice.tsv'
$env:XYO_SOURCE_DRY_PLANT_WASHED_LOOT=Join-Path $a 'source-dry-plant-washed-loot.tsv'
$env:XYO_SOURCE_DRY_PLANT_FLUID_WASH=Join-Path $a 'source-dry-plant-fluid-wash.tsv'
$env:XYO_SOURCE_DRY_PLANT_MANUAL_BUCKET=Join-Path $a 'source-dry-plant-manual-bucket.tsv'
$env:XYO_SOURCE_MANUAL_BUCKET=Join-Path $a 'source-manual-bucket.tsv'
$env:XYO_SOURCE_INSIDE_FLUID_RAY=Join-Path $a 'source-inside-fluid-ray.tsv'
$env:XYO_SOURCE_FLUID_WASHED_LOOT=Join-Path $a 'source-fluid-washed-block-loot.tsv'
$env:XYO_SOURCE_HIVE_MODELS=Join-Path $a 'source-hive-model-texture.tsv'
$env:XYO_LEAF_MIP_REFERENCE=Join-Path $a 'source-leaf-mipmap-oracle-five-species.tsv'
$env:XYO_LEAF_COLOR_REFERENCE="$r/qa/milestone-176dev-leaf-visual-reference/source-leaf-colors.tsv"
$env:XYO_DECORATOR_MIP_REFERENCE=Join-Path $a 'source-decorator-mipmap-oracle.tsv'
$env:XYO_VINE_COLOR_REFERENCE=Join-Path $a 'source-vine-color-oracle.tsv'
$env:XYO_ALL_OPAQUE_MEAN_MIP_REFERENCE=Join-Path $a 'source-static-opaque-mean-mipmap-oracle.tsv'
$env:XYO_ALL_CUTOUT_MIP_REFERENCE=Join-Path $a 'source-static-cutout-mipmap-oracle.tsv'
$env:XYO_CACTUS_BIASED_MIP_REFERENCE=Join-Path $a 'source-cactus-biased-mip.tsv'
Set-Location "$q/native-run"
$names=& $exe --list; if($LASTEXITCODE){throw 'Debug list failed'};$names|Set-Content "$q/dry-atlas-debug-discovery.log"
$tests=@('assets::source_dry_vegetation_model_geometry_when_supplied','assets::source_cactus_world_geometry_when_supplied','assets::source_cracking_ice_world_geometry_when_supplied','assets::source_dripleaf_model_geometry_when_supplied','assets::source_sugar_cane_model_geometry_when_supplied','assets::source_hanging_roots_cross_and_rooted_dirt_weighted_models_when_supplied','assets::source_pale_carpet_models_when_supplied','assets::source_spore_blossom_model_when_supplied')
foreach($test in $tests){if($names -notcontains ($test + ": test")){throw "Exact atlas test absent $test"}}
$tests|Set-Content "$q/dry-atlas-debug-plan.txt"
@{artifact=$artifact.executable;staged=$exe;sha256=$sha;names=$tests;metadata=$meta.candidateCount}|ConvertTo-Json -Depth 4 | Set-Content "$q/dry-atlas-debug-seal.json"
$fail=0
foreach($name in $tests){$safe=($name -replace '::','-');$log="$q/atlas-targeted-$safe.log";if(Test-Path $log){throw "Duplicate $name"};& $exe --exact $name --nocapture --test-threads=1 *> $log;$c=$LASTEXITCODE;$c|Set-Content "$q/atlas-targeted-$safe.exit.txt";$out=Get-Content $log -Raw;if($c-or$out-notmatch '1 passed; 0 failed'){++$fail};Write-Output "$name exit=$c";if($c){Get-Content $log -Tail 12}}
$fail|Set-Content "$q/dry-atlas-debug-failures.txt";if($fail){exit 1};exit 0
