$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot;$src="$r\qa\visual-source-leaf-audit";$t="$r\target\fluid-unload-private"
if((gc "$q\private-source-test-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Exact private test build incomplete'}
$env:XYO_WIDE_ID_REFERENCE="$r\qa\milestone-139dev-wide-native-id"
$env:XYO_SOURCE_FLUID_RUNTIME_PROFILE="$src\source-fluid-runtime-profile.tsv"
$env:XYO_SOURCE_FLUID_BOUNDARY_SLICE="$src\source-fluid-boundary-slice.tsv"
$env:XYO_SOURCE_MANUAL_BUCKET_PROFILE="$src\source-manual-bucket-profile.tsv"
$env:XYO_SOURCE_FLUID_MIXED_TICKS="$src\source-fluid-mixed-ticks.tsv"
$env:XYO_SOURCE_FLUID_SCHEDULER_FASTUTIL="$src\source-fluid-scheduler-fastutil.tsv"
$env:XYO_SOURCE_MIXED_FLUID_WORLD="$src\source-mixed-fluid-world-scheduler.tsv"
$env:XYO_MIXED_FLUID_WORLD_REPORT="$q\source-mixed-world-actual.tsv"
$env:XYO_SOURCE_FLUID_CHUNK_UNLOAD="$src\source-fluid-chunk-unload.tsv"
$env:XYO_SOURCE_FLUID_CHUNK_ALWAYS="$src\source-fluid-chunk-always-active.tsv"
$env:XYO_FLUID_CHUNK_ALWAYS_REPORT="$q\source-unload-always-actual.tsv"
$env:XYO_SOURCE_FLUID_PARKED_TICKS="$src\source-fluid-parked-ticks.tsv"
$env:XYO_FLUID_CHUNK_UNLOAD_REPORT="$q\source-unload-world-actual.tsv"
$log=gc "$q\private-source-test-build.log" -Raw;$match=[regex]::Match($log,'Executable unittests src[\\/]main\.rs \(([^\r\n]+\.exe)\)');if(!$match.Success){throw 'Exact test executable not discoverable from actual Cargo output'};$exe=$match.Groups[1].Value;if(!(Test-Path $exe)){throw 'Exact test path missing'}
$hash=(Get-FileHash $exe).Hash;$hash|Set-Content "$q\private-source-test-sha256.txt" -Encoding ascii
foreach($filter in @('source_actual_fluid_chunk_unload','source_actual_fluid_chunk_always_active','source_fluid_chunk_unload_parked_resave','source_fluid_parked_repeat_and_absent_attempts','mixed_fluid','source_actual_fastutil_next_container_map_when_supplied')){
 $prefix="$q\source-leaf-$filter";$proc=Start-Process -FilePath $exe -ArgumentList @($filter,'--nocapture','--test-threads=1') -WorkingDirectory $r -RedirectStandardOutput "$prefix.stdout.log" -RedirectStandardError "$prefix.stderr.log" -WindowStyle Hidden -PassThru; $proc.WaitForExit();$proc.ExitCode|Set-Content "$prefix.exit.txt" -Encoding ascii; $actual=gc "$prefix.stdout.log" -Raw; $actual; if($proc.ExitCode -ne 0 -or $actual -notmatch 'running [1-9][0-9]* tests?'){gc "$prefix.stderr.log" -Tail 12;exit 1}
};exit 0
