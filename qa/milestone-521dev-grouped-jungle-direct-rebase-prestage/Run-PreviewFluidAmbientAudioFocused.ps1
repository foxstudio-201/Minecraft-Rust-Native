param([Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$ExpectedCandidate,[Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$ExpectedSourceMapSha,[switch]$RetryConfirmedTerminal)
$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$exe="$r\target\grouped-jungle-direct-rebase-private\release\xyocraft2641.exe";$helper="$r\qa\milestone-512dev-fluid-weather-effects-prestage\QAAudioProcessLoopback-build-c977d4afb9944de98638e662a290807d\QAAudioProcessLoopback.exe"
if((Get-FileHash -LiteralPath $exe).Hash-ne$ExpectedCandidate-or(Get-FileHash -LiteralPath $helper).Hash-ne'C09FDBCEC250EE835A50BDF5E9B2C7C4853C393EF0D5D2070EBCE4BE921FC136'){throw 'candidate/helper changed'}
if((Get-FileHash "$q\candidate-source-lineage.json").Hash-ne$ExpectedSourceMapSha){throw 'source seal changed'}
if(Get-Process xyocraft2641,AshenWilds,QAAudioProcessLoopback,cargo,rustc,javaw -EA SilentlyContinue){throw 'Other game/capture/compiler active'}
if(Test-Path -LiteralPath "$q\audio-process-review-approved.json"){throw 'Existing independent audio approval; reconcile rather than re-capture'}
foreach($existing in Get-ChildItem -LiteralPath $q -Directory -Filter 'fluid-ambient-audio-process-proof-*'){
 $existingDir=$existing.FullName;$candidateExit=Join-Path $existingDir 'candidate.exit.txt';$helperExit=Join-Path $existingDir 'capture.exit.txt'
 if(!(Test-Path -LiteralPath $candidateExit)-or!(Test-Path -LiteralPath $helperExit)){throw "Unconfirmed audio attempt preserved: $existingDir; do not launch duplicate"}
 $ce=(gc -LiteralPath $candidateExit -Raw).Trim();$he=(gc -LiteralPath $helperExit -Raw).Trim();if($ce-notmatch'^-?\d+$'-or$he-notmatch'^-?\d+$'){throw "Invalid prior actual exit record $existingDir"}
 if($ce-eq'0'-and$he-eq'0'){
  $launch=gc (Join-Path $existingDir 'candidate-launch.json') -Raw|ConvertFrom-Json
  if($launch.sha-eq$ExpectedCandidate){throw "Prior actual audio pair for exact candidate exited zero; review original evidence instead of duplicate: $existingDir"}
  throw "Prior audio belongs to another candidate; preserve and reconcile before new attempt: $existingDir"
 }
 if(!$RetryConfirmedTerminal){throw "Prior terminal nonzero audio attempt $existingDir; explicit confirmed terminal retry required"}
}
$out="$q\fluid-ambient-audio-process-proof-$([guid]::NewGuid().ToString('N'))";New-Item -ItemType Directory $out|Out-Null
$env:XYO_FLUID_AMBIENT_AUDIO_QA='1';$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar';$assets='C:\Users\user\AppData\Local\XyoLauncher\shared\assets';$args='--xyolauncher --world "'+"$out\isolated.xyo"+'" --seed 2641 --reference-jar "'+$jar+'" --assets-root "'+$assets+'" --native-proof "'+$out+'"'
$p=Start-Process -FilePath $exe -ArgumentList $args -WorkingDirectory $r -WindowStyle Hidden -RedirectStandardOutput "$out\candidate.stdout.log" -RedirectStandardError "$out\candidate.stderr.log" -PassThru
Remove-Item Env:XYO_FLUID_AMBIENT_AUDIO_QA
$ft=$p.StartTime.ToUniversalTime().ToFileTimeUtc()
[ordered]@{pid=$p.Id;creationFiletime="$ft";image=$exe;sha=$ExpectedCandidate;helperSha=(Get-FileHash $helper).Hash;startUtc=$p.StartTime.ToUniversalTime().ToString('o')}|ConvertTo-Json|Set-Content "$out\candidate-launch.json"
$started=[Diagnostics.Stopwatch]::StartNew();while(!(Test-Path "$out\audio-ready.txt")){if($p.HasExited){$p.ExitCode|Set-Content "$out\candidate.exit.txt";throw "Actual candidate audio preparation failed: $out"};if($started.Elapsed.TotalSeconds-gt30){throw "Candidate did not become ready; preserve running process/receipt $out"};Start-Sleep -Milliseconds 50}
if((gc "$out\audio-ready.txt" -Raw).Trim()-ne"$($p.Id)"){throw "Audio-ready PID mismatch $out"}
$ha="$($p.Id) $ft "+'"'+$exe+'" '+$ExpectedCandidate+' 24000 "'+$out+'"'
$h=Start-Process -FilePath $helper -ArgumentList $ha -WorkingDirectory $r -WindowStyle Hidden -RedirectStandardOutput "$out\capture.stdout.log" -RedirectStandardError "$out\capture.stderr.log" -PassThru
if(!$h.WaitForExit(55000)){throw "Capture helper has no confirmed exit $out"};$h.ExitCode|Set-Content "$out\capture.exit.txt"
if(!$p.WaitForExit(60000)){throw "Candidate has no confirmed exit $out"};$p.ExitCode|Set-Content "$out\candidate.exit.txt"
if((Get-FileHash $exe).Hash-ne$ExpectedCandidate){throw 'Candidate changed'}
if($p.ExitCode-or$h.ExitCode){Get-Content "$out\candidate.stderr.log","$out\capture.stderr.log";if(Test-Path "$out\audio-error.txt"){Get-Content "$out\audio-error.txt"};throw "Actual audio HOLD candidate=$($p.ExitCode) capture=$($h.ExitCode) evidence=$out"}
if(!(Test-Path "$out\QAAudioProcessLoopback.receipt.json")-or(gc "$out\audio-process-pass.txt" -Raw).Trim()-ne'PASS_SOURCE_EVENT_SUBMISSION_ONLY_CAPTURE_REVIEW_REQUIRED'){throw "Audio actual output incomplete $out"}
$events=gc -LiteralPath "$out\audio-event-ledger.tsv" -Raw
$eventsExpected=[ordered]@{
 WATER_AMBIENT=@(0.852547824,0.546657443,'-2505524844430292203',@(8.5,160.5,8.5),'e75c6077b1bfa4a791d62d9951d6e8891757ad1c')
 LAVA_POP=@(0.293734759,0.903807700,'-2505524844430292203',@(8.478554271161,161.,8.083349124994),'9297374242fa6116dbc30ef6778d30d1e73b5f8b')
 LAVA_AMBIENT=@(0.388326198,1.04411924,'-7283665669609482991',@(8.,160.,8.),'fac082b27d0637fec11f0f150c440a44b13afa8a')
}
$control="SOURCE_ACTUAL_FLUID_AMBIENT_CONTROL`twater_flow3_t38`topen_lava_pop_t119`topen_lava_ambient_t206`tcovered_lava_256_calls_no_event_rng_exact=true`tcategory=AMBIENT"
if([regex]::Matches($events,'(?m)^\d+\t'+[regex]::Escape($control)+'\r?$').Count-ne1){throw 'Original exact ambient source event/quiet controls missing'}
$inv=[Globalization.CultureInfo]::InvariantCulture
foreach($cue in $eventsExpected.Keys){$v=$eventsExpected[$cue];$begin=[regex]::Matches($events,'(?m)^\d+\t'+$cue+'_BEGIN\t([^\t\r\n]+)\t([^\t\r\n]+)\t(-?\d+)\t(\[[^\r\n]+\])\r?$');if($begin.Count-ne1){throw "Ambient begin missing $cue"};$g=$begin[0].Groups
if([single]::Parse($g[1].Value,$inv)-ne[single]$v[0]-or[single]::Parse($g[2].Value,$inv)-ne[single]$v[1]-or$g[3].Value-ne$v[2]){throw "Ambient source cue float/seed mismatch $cue"}
$pos=$g[4].Value|ConvertFrom-Json;if(@($pos).Count-ne3){throw "Ambient source position width $cue"};for($i=0;$i-lt3;$i++){if([math]::Abs([double]$pos[$i]-[double]$v[3][$i])-gt2e-12){throw "Ambient source position mismatch $cue"}}
if([regex]::Matches($events,'(?m)^\d+\t'+$cue+'_SUBMITTED\t'+$v[4]+'\r?$').Count-ne1){throw "Ambient original asset hash mismatch $cue"}
}
foreach($row in @('capture_active_no_event_control','actual_playback_calls_end')){if([regex]::Matches($events,'(?m)^\d+\t'+[regex]::Escape($row)+'\r?$').Count-ne1){throw "Actual source handshake missing/duplicate: $row"}}
"ACTUAL_PROCESS_ONLY_AUDIO_COMPLETED (independent review required) candidate=$ExpectedCandidate proof=$out"
