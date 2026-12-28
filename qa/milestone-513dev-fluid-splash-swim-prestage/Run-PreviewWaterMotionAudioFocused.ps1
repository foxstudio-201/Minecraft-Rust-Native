param([Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$ExpectedCandidate,[Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$ExpectedSourceMapSha)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$exe="$r\target\fluid-splash-swim-private\release\xyocraft2641.exe";$helper="$r\qa\milestone-512dev-fluid-weather-effects-prestage\QAAudioProcessLoopback-build-c977d4afb9944de98638e662a290807d\QAAudioProcessLoopback.exe"
if((Get-FileHash -LiteralPath $exe).Hash-ne$ExpectedCandidate-or(Get-FileHash -LiteralPath $helper).Hash-ne'C09FDBCEC250EE835A50BDF5E9B2C7C4853C393EF0D5D2070EBCE4BE921FC136'){throw 'candidate/helper changed'}
if((Get-FileHash "$q\candidate-source-lineage.json").Hash-ne$ExpectedSourceMapSha){throw 'source seal changed'}
if(Get-Process xyocraft2641,AshenWilds,QAAudioProcessLoopback,cargo,rustc,javaw -EA SilentlyContinue){throw 'Other game/capture/compiler active'}
$out="$q\motion-audio-process-proof-$([guid]::NewGuid().ToString('N'))";New-Item -ItemType Directory $out|Out-Null
$env:XYO_WATER_MOTION_AUDIO_PROCESS_ONLY_QA='1';$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets';$args='--xyolauncher --world "'+"$out\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+$out+'"'
$p=Start-Process -FilePath $exe -ArgumentList $args -WorkingDirectory $r -WindowStyle Hidden -RedirectStandardOutput "$out\candidate.stdout.log" -RedirectStandardError "$out\candidate.stderr.log" -PassThru
Remove-Item Env:XYO_WATER_MOTION_AUDIO_PROCESS_ONLY_QA
$ft=$p.StartTime.ToUniversalTime().ToFileTimeUtc()
[ordered]@{pid=$p.Id;creationFiletime="$ft";image=$exe;sha=$ExpectedCandidate;helperSha=(Get-FileHash $helper).Hash;startUtc=$p.StartTime.ToUniversalTime().ToString('o')}|ConvertTo-Json|Set-Content "$out\candidate-launch.json"
$started=[Diagnostics.Stopwatch]::StartNew();while(!(Test-Path "$out\audio-ready.txt")){if($p.HasExited){$p.ExitCode|Set-Content "$out\candidate.exit.txt";throw "Actual candidate audio preparation failed: $out"};if($started.Elapsed.TotalSeconds-gt30){throw "Candidate did not become ready; preserve running process/receipt $out"};Start-Sleep -Milliseconds 50}
if((gc "$out\audio-ready.txt" -Raw).Trim()-ne"$($p.Id)"){throw "Audio-ready PID mismatch $out"}
$ha="$($p.Id) $ft "+'"'+$exe+'" '+$ExpectedCandidate+' 17000 "'+$out+'"'
$h=Start-Process -FilePath $helper -ArgumentList $ha -WorkingDirectory $r -WindowStyle Hidden -RedirectStandardOutput "$out\capture.stdout.log" -RedirectStandardError "$out\capture.stderr.log" -PassThru
if(!$h.WaitForExit(35000)){throw "Capture helper has no confirmed exit $out"};$h.ExitCode|Set-Content "$out\capture.exit.txt"
if(!$p.WaitForExit(40000)){throw "Candidate has no confirmed exit $out"};$p.ExitCode|Set-Content "$out\candidate.exit.txt"
if((Get-FileHash $exe).Hash-ne$ExpectedCandidate){throw 'Candidate changed'}
if($p.ExitCode-or$h.ExitCode){Get-Content "$out\candidate.stderr.log","$out\capture.stderr.log";if(Test-Path "$out\audio-error.txt"){Get-Content "$out\audio-error.txt"};throw "Actual audio HOLD candidate=$($p.ExitCode) capture=$($h.ExitCode) evidence=$out"}
if(!(Test-Path "$out\QAAudioProcessLoopback.receipt.json")-or(gc "$out\audio-process-pass.txt" -Raw).Trim()-ne'PASS_SOURCE_EVENT_SUBMISSION_ONLY_CAPTURE_REVIEW_REQUIRED'){throw "Audio actual output incomplete $out"}
"ACTUAL_PROCESS_ONLY_AUDIO_COMPLETED (independent review required) candidate=$ExpectedCandidate proof=$out"
