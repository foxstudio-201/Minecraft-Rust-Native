$ErrorActionPreference='Stop'
$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
if((Get-Content "$q/dry-targeted-debug-compile-v2-exit.txt" -Raw).Trim() -ne '0'){throw 'Targeted debug compile incomplete'}
$meta=Get-Content "$q/candidate-installed-metadata.json" -Raw|ConvertFrom-Json
if((Get-FileHash "$q/candidate-installed-metadata.json").Hash-ne'FCF845C781A363A65D45B63CB6DF58555BC80641AA9D2C0DA17A7F7BBF8166E2'){throw 'Metadata map identity'}
$old=Get-Content "$r/qa/milestone-518dev-grouped-cactus-ice-rebase-prestage/source-fixture-fluid-runtime.preview.json" -Raw|ConvertFrom-Json
$artifact=@(Get-Content "$q/dry-targeted-debug-compile-v2.jsonl"|ForEach-Object{try{$j=$_|ConvertFrom-Json -EA Stop;if($j.reason-eq'compiler-artifact'-and$j.executable-and$j.profile.test){$j}}catch{}})|Select-Object -Last 1
if(!$artifact -or !$artifact.executable){throw 'No exact actual test artifact'}
$stage="$q/debug-targeted-test-v2";if(Test-Path $stage){throw 'Targeted debug stage already present'}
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
Set-Location "$q/native-run"
$names=& $exe --list; if($LASTEXITCODE){throw 'Debug list failed'};$names|Set-Content "$q/dry-targeted-debug-v2-discovery.log"
$tests=@($names|Where-Object{$_ -match '^(.*dry_(vegetation|plant).*|fluid_runtime::source_fluid_runtime_collision_profile_when_supplied|manual_bucket::original_manual_bucket_eligibility_when_supplied|world::source_ice_melt_first_fluid_tick_bridge_when_supplied|world::source_fluid_runtime_controls::washed_no_tool_loot_when_supplied|world::source_manual_bucket_controls::source_manual_bucket_pure_plant_when_supplied|world::source_manual_bucket_controls::source_inside_fluid_ray_when_supplied): test$'}|ForEach-Object{$_ -replace ': test$',''})
$tests=@($tests|Where-Object{$_ -notin @("world::source_dry_vegetation_v40_migration_when_supplied","worldgen::source_dry_vegetation_worldgen_combined_when_supplied")});if($tests.Count-ne18){throw "Exact fast target list $($tests.Count), expected18"}
$tests|Set-Content "$q/dry-targeted-debug-v2-plan.txt"
@{artifact=$artifact.executable;staged=$exe;sha256=$sha;names=$tests;metadata=$meta.candidateCount}|ConvertTo-Json -Depth 4 | Set-Content "$q/dry-targeted-debug-v2-seal.json"
$fail=0
foreach($name in $tests){$safe=($name -replace '::','-');$log="$q/targeted-v2-$safe.log";if(Test-Path $log){throw "Duplicate $name"};& $exe --exact $name --nocapture --test-threads=1 *> $log;$c=$LASTEXITCODE;$c|Set-Content "$q/targeted-v2-$safe.exit.txt";$out=Get-Content $log -Raw;if($c-or$out-notmatch '1 passed; 0 failed'){++$fail};Write-Output "$name exit=$c";if($c){Get-Content $log -Tail 12}}
$fail|Set-Content "$q/dry-targeted-debug-v2-failures.txt";if($fail){exit 1};exit 0
