param([Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$ExpectedCandidate,[Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$ExpectedSourceMapSha,[switch]$RetryConfirmedTerminal)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$exe="$r\target\item-fluid-swept-private\release\xyocraft2641.exe";$helper="$r\qa\milestone-512dev-fluid-weather-effects-prestage\QAAudioProcessLoopback-build-c977d4afb9944de98638e662a290807d\QAAudioProcessLoopback.exe"
if((Get-FileHash -LiteralPath $exe).Hash-ne$ExpectedCandidate-or(Get-FileHash -LiteralPath $helper).Hash-ne'C09FDBCEC250EE835A50BDF5E9B2C7C4853C393EF0D5D2070EBCE4BE921FC136'){throw 'candidate/helper changed'}
if((Get-FileHash "$q\candidate-source-lineage.json").Hash-ne$ExpectedSourceMapSha){throw 'source seal changed'}
if(Get-Process xyocraft2641,AshenWilds,QAAudioProcessLoopback,cargo,rustc,javaw -EA SilentlyContinue){throw 'Other game/capture/compiler active'}
if(Test-Path -LiteralPath "$q\audio-process-review-approved.json"){throw 'Existing independent audio approval; reconcile rather than re-capture'}
foreach($existing in Get-ChildItem -LiteralPath $q -Directory -Filter 'item-fluid-swept-audio-process-proof-*'){
 $existingDir=$existing.FullName;$candidateExit=Join-Path $existingDir 'candidate.exit.txt';$helperExit=Join-Path $existingDir 'capture.exit.txt'
 if(!(Test-Path -LiteralPath $candidateExit)-or!(Test-Path -LiteralPath $helperExit)){throw "Unconfirmed audio attempt preserved: $existingDir; do not launch duplicate"}
 $ce=(gc -LiteralPath $candidateExit -Raw).Trim();$he=(gc -LiteralPath $helperExit -Raw).Trim();if($ce-notmatch'^-?\d+$'-or$he-notmatch'^-?\d+$'){throw "Invalid prior actual exit record $existingDir"}
 if($ce-eq'0'-and$he-eq'0'){
  $launch=gc (Join-Path $existingDir 'candidate-launch.json') -Raw|ConvertFrom-Json
  if($launch.sha-eq$ExpectedCandidate){throw "Prior actual audio pair for exact candidate exited zero; review original evidence instead of duplicate: $existingDir"}
  $priorArchive=Join-Path $q 'failed-exact-23C2CA-before-draw-frame-assertion\xyocraft2641.exe'
  if($launch.sha-ne'23C2CA86148D914716F90731FD3DD66BEA5744CF534F1DED9BE90687C0BD5D5F'-or(Get-FileHash -LiteralPath $priorArchive).Hash-ne$launch.sha){throw "Prior audio belongs to unverified candidate: $existingDir"}
  continue # Distinct exact failed GPU candidate is archived; prior audio remains immutable evidence.
 }
 if(!$RetryConfirmedTerminal){throw "Prior terminal nonzero audio attempt $existingDir; explicit confirmed terminal retry required"}
}
$out="$q\item-fluid-swept-audio-process-proof-$([guid]::NewGuid().ToString('N'))";New-Item -ItemType Directory $out|Out-Null
$env:XYO_ITEM_FLUID_SWEPT_AUDIO_QA='1';$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets';$args='--xyolauncher --world "'+"$out\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+$out+'"'
$p=Start-Process -FilePath $exe -ArgumentList $args -WorkingDirectory $r -WindowStyle Hidden -RedirectStandardOutput "$out\candidate.stdout.log" -RedirectStandardError "$out\candidate.stderr.log" -PassThru
Remove-Item Env:XYO_ITEM_FLUID_SWEPT_AUDIO_QA
$ft=$p.StartTime.ToUniversalTime().ToFileTimeUtc()
[ordered]@{pid=$p.Id;creationFiletime="$ft";image=$exe;sha=$ExpectedCandidate;helperSha=(Get-FileHash $helper).Hash;startUtc=$p.StartTime.ToUniversalTime().ToString('o')}|ConvertTo-Json|Set-Content "$out\candidate-launch.json"
$started=[Diagnostics.Stopwatch]::StartNew();while(!(Test-Path "$out\audio-ready.txt")){if($p.HasExited){$p.ExitCode|Set-Content "$out\candidate.exit.txt";throw "Actual candidate audio preparation failed: $out"};if($started.Elapsed.TotalSeconds-gt30){throw "Candidate did not become ready; preserve running process/receipt $out"};Start-Sleep -Milliseconds 50}
if((gc "$out\audio-ready.txt" -Raw).Trim()-ne"$($p.Id)"){throw "Audio-ready PID mismatch $out"}
$ha="$($p.Id) $ft "+'"'+$exe+'" '+$ExpectedCandidate+' 10000 "'+$out+'"'
$h=Start-Process -FilePath $helper -ArgumentList $ha -WorkingDirectory $r -WindowStyle Hidden -RedirectStandardOutput "$out\capture.stdout.log" -RedirectStandardError "$out\capture.stderr.log" -PassThru
if(!$h.WaitForExit(35000)){throw "Capture helper has no confirmed exit $out"};$h.ExitCode|Set-Content "$out\capture.exit.txt"
if(!$p.WaitForExit(40000)){throw "Candidate has no confirmed exit $out"};$p.ExitCode|Set-Content "$out\candidate.exit.txt"
if((Get-FileHash $exe).Hash-ne$ExpectedCandidate){throw 'Candidate changed'}
if($p.ExitCode-or$h.ExitCode){Get-Content "$out\candidate.stderr.log","$out\capture.stderr.log";if(Test-Path "$out\audio-error.txt"){Get-Content "$out\audio-error.txt"};throw "Actual audio HOLD candidate=$($p.ExitCode) capture=$($h.ExitCode) evidence=$out"}
if(!(Test-Path "$out\QAAudioProcessLoopback.receipt.json")-or(gc "$out\audio-process-pass.txt" -Raw).Trim()-ne'PASS_SOURCE_EVENT_SUBMISSION_ONLY_CAPTURE_REVIEW_REQUIRED'){throw "Audio actual output incomplete $out"}
$events=gc -LiteralPath "$out\audio-event-ledger.tsv" -Raw
foreach($row in @("SOURCE_ACTUAL_ITEM_CONTROL`tlethal_hp=-3`tpreviously_not_burning_no_fizz=true`tprior_fire_extinguish_hp=1`tcategory=AMBIENT","ITEM_BURN_BEGIN`t0.4`t2.34567","ITEM_BURN_SUBMITTED`tbd76df5c882dc4b65925a8b25c0e7dbebef9bb2e","ITEM_EXTINGUISH_BEGIN`t0.7`t1.6334567","ITEM_EXTINGUISH_SUBMITTED`tbd76df5c882dc4b65925a8b25c0e7dbebef9bb2e","capture_active_no_event_control","actual_playback_calls_end")){if([regex]::Matches($events,'(?m)^\d+\t'+[regex]::Escape($row)+'\r?$').Count-ne1){throw "Actual audio source event missing/duplicate: $row"}}
"ACTUAL_PROCESS_ONLY_AUDIO_COMPLETED (independent review required) candidate=$ExpectedCandidate proof=$out"
