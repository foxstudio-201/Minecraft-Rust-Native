$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
$dir=Join-Path $PSScriptRoot ('QAAttemptSynthetic-'+[Guid]::NewGuid().ToString('N'))
$null=New-Item -ItemType Directory -Path $dir
$ledger=Join-Path $dir 'ledger'
$helper=Join-Path $PSScriptRoot 'QAAttemptLedger.ps1'
$exe=Join-Path $dir 'QAAttemptFake.exe'
Copy-Item -LiteralPath "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -Destination $exe
$fake=Join-Path $dir 'QAAttemptFake.ps1'
@('param([string]$Mode)','Start-Sleep -Milliseconds 350','if($Mode -like ''Output*''){if(!(Test-Path -LiteralPath $env:XYO_ATTEMPT_SYNTH_INPUT)){exit 8};if((Get-Content -LiteralPath $env:XYO_ATTEMPT_SYNTH_INPUT -Raw).Trim() -ne ''synthetic dataset''){exit 9};if(!(Test-Path -LiteralPath $env:XYO_ATTEMPT_SYNTH_DIR -PathType Container)){exit 10};Set-Content -LiteralPath $env:XYO_ATTEMPT_SYNTH_OUT -Value $env:XYO_ATTEMPT_SYNTH_OUT}',"Write-Output 'running 2 tests'",'if($Mode -like ''Grouped*''){Write-Output ''test example::one ... ok'';if($Mode-eq''GroupedDuplicate''){Write-Output ''test example::one ... ok''}elseif($Mode-ne''GroupedMissingCompletion''){Write-Output ''test example::two ... ok''};Write-Output ''successes:'';if($Mode-eq''GroupedUnknownOutput''){Write-Output ''---- example::unknown stdout ----''}else{Write-Output ''---- example::one stdout ----''};Write-Output ''source_marker=grouped'';Write-Output ''test example::two ... ok'';Write-Output ''ok'';if($Mode-eq''GroupedDuplicateOutput''){Write-Output ''---- example::one stdout ----'';Write-Output ''duplicate group''};Write-Output ''successes:'';if($Mode-ne''GroupedBadList''){Write-Output ''    example::one''};Write-Output ''    example::two''}elseif($Mode -like ''Split*''){Write-Output ''test example::one ... source_marker=one'';Write-Output ''source_marker=two'';if($Mode-ne''SplitMissing''){Write-Output ''ok''};if($Mode-eq''SplitDuplicate''){Write-Output ''test example::one ... ok''}else{Write-Output ''test example::two ... ok''}}else{Write-Output ''test example::one ... ok'';if($Mode-ne''CountMismatch''){Write-Output ''test example::two ... ok''}}',"Write-Output 'test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s'",'if($Mode-eq''ExitMismatch''){exit 7};exit 0') | Set-Content -LiteralPath $fake -Encoding UTF8
$list=Join-Path $dir 'QAAttemptList.txt';@('example::one: test','example::two: test','','2 tests, 0 benchmarks')|Set-Content -LiteralPath $list
$dataset=Join-Path $dir 'QAAttemptDataset.txt';'synthetic dataset'|Set-Content -LiteralPath $dataset
$source=Join-Path $dir 'QAAttemptSource.txt';'synthetic source map'|Set-Content -LiteralPath $source
function Artifact($p){[ordered]@{path=$p;sha256=(Get-FileHash -LiteralPath $p).Hash}}
function Run($mode){
 $plan=Join-Path $dir ('QAAttemptPlan-'+$mode+'.json')
 $spec=[ordered]@{schema=1;runtime=(Artifact $exe);test=(Artifact $exe);datasetMap=(Artifact $dataset);sourceMap=(Artifact $source);testList=(Artifact $list);expectedCount=2;workingDirectory=$dir;arguments=('-NoLogo -NoProfile -NonInteractive -File "'+$fake+'" '+$mode)}
 if($mode -like 'Split*' -and $mode -ne 'SplitDisabled'){$spec.arguments += ' --nocapture --test-threads=1'}
 if($mode -like 'Grouped*'){$spec.arguments += ' --show-output --test-threads=4'}
 if($mode -like 'Output*'){
  $spec.outputEnvs=[ordered]@{XYO_ATTEMPT_SYNTH_OUT='results\child.txt';XYO_ATTEMPT_SYNTH_INPUT='inputs\dataset.txt';XYO_ATTEMPT_SYNTH_DIR='results'}
  $spec.preparedDirectories=@('results')
  $spec.sealedCopies=@([ordered]@{path=$dataset;sha256=(Get-FileHash -LiteralPath $dataset).Hash;destination='inputs\dataset.txt'})
 }
 $spec|ConvertTo-Json -Depth 8|Set-Content -LiteralPath $plan -Encoding UTF8
 & $helper -Action Start -RunId 'synthetic' -LedgerRoot $ledger -Plan $plan
}
$a=Run CountMismatch
$b=Run ExitMismatch
$c=Run Complete
if($a.status-ne'HOLD_TERMINAL' -or $b.status-ne'HOLD_TERMINAL' -or $c.status-ne'PASS'){throw "Unexpected synthetic verdicts: $($a.status),$($b.status),$($c.status)"}
if(@(@($a.attemptPath,$b.attemptPath,$c.attemptPath)|Sort-Object -Unique).Count-ne3){throw 'Attempt paths not unique'}
$ra=Get-Content -LiteralPath $a.receipt -Raw|ConvertFrom-Json
$rb=Get-Content -LiteralPath $b.receipt -Raw|ConvertFrom-Json
$rc=Get-Content -LiteralPath $c.receipt -Raw|ConvertFrom-Json
if($ra.actualExitCode-ne0 -or $rb.actualExitCode-ne7 -or $rc.actualExitCode-ne0 -or $rc.completedCount-ne2){throw 'Actual receipt mismatch'}
$stale=Join-Path $ledger ('stale\'+[Guid]::NewGuid().ToString('N'));$null=New-Item -ItemType Directory -Path $stale -Force
@{owner=@{pid=$PID;startTicks='1'}}|ConvertTo-Json|Set-Content -LiteralPath (Join-Path $stale 'owner.json')
$refused=$false
try{& $helper -Action Start -RunId stale -LedgerRoot $ledger -Plan (Join-Path $dir 'QAAttemptPlan-Complete.json')|Out-Null}catch{if($_.Exception.Message-notmatch'Refusing relaunch'){throw};$refused=$true}
if(!$refused){throw 'Stale running attempt was relaunched'}
$reconciled=@(& $helper -Action Reconcile -RunId synthetic -LedgerRoot $ledger)
if(@($reconciled|Where-Object status -eq PASS).Count-ne1){throw 'Reconcile changed terminal results'}
$staleStatus=& $helper -Action Reconcile -RunId stale -LedgerRoot $ledger
if($staleStatus.status-ne'HOLD_UNCERTAIN'){throw 'Stale status not uncertain'}
$live=Join-Path $ledger ('live\'+[Guid]::NewGuid().ToString('N'));$null=New-Item -ItemType Directory -Path $live -Force
@{owner=@{pid=$PID;startTicks=(Get-Process -Id $PID).StartTime.ToUniversalTime().Ticks.ToString()}}|ConvertTo-Json|Set-Content -LiteralPath (Join-Path $live 'owner.json')
$liveStatus=& $helper -Action Reconcile -RunId live -LedgerRoot $ledger
if($liveStatus.status-ne'RUNNING'){throw 'Live owner not recognized'}
$liveRefused=$false
try{& $helper -Action Start -RunId live -LedgerRoot $ledger -Plan (Join-Path $dir 'QAAttemptPlan-Complete.json')|Out-Null}catch{if($_.Exception.Message-notmatch'Refusing relaunch'){throw};$liveRefused=$true}
if(!$liveRefused){throw 'Live attempt was relaunched'}
$original=[IO.File]::ReadAllBytes($dataset)
try{
 Add-Content -LiteralPath $dataset -Value 'synthetic mutation'
 $changed=@(& $helper -Action Reconcile -RunId synthetic -LedgerRoot $ledger|Where-Object attemptPath -eq $c.attemptPath)
 if($changed.Count-ne1 -or $changed[0].status-ne'HOLD_UNCERTAIN'){throw 'Changed dataset did not invalidate PASS'}
}finally{[IO.File]::WriteAllBytes($dataset,$original)}
$restored=@(& $helper -Action Reconcile -RunId synthetic -LedgerRoot $ledger|Where-Object attemptPath -eq $c.attemptPath)
if($restored[0].status-ne'PASS'){throw 'Restored synthetic input not recognized'}
$oldOut=[Environment]::GetEnvironmentVariable('XYO_ATTEMPT_SYNTH_OUT','Process')
$oldIn=[Environment]::GetEnvironmentVariable('XYO_ATTEMPT_SYNTH_INPUT','Process')
$oldDir=[Environment]::GetEnvironmentVariable('XYO_ATTEMPT_SYNTH_DIR','Process')
try{
 [Environment]::SetEnvironmentVariable('XYO_ATTEMPT_SYNTH_OUT','original-sentinel','Process')
 if(Test-Path -LiteralPath 'Env:XYO_ATTEMPT_SYNTH_INPUT'){Remove-Item -LiteralPath 'Env:XYO_ATTEMPT_SYNTH_INPUT'}
 if(Test-Path -LiteralPath 'Env:XYO_ATTEMPT_SYNTH_DIR'){Remove-Item -LiteralPath 'Env:XYO_ATTEMPT_SYNTH_DIR'}
 $d=Run OutputFirst;$e=Run OutputSecond
 if($d.status-ne'PASS' -or $e.status-ne'PASS' -or $d.attemptPath-eq$e.attemptPath){throw "Output attempt verdicts: $($d.status), $($e.status)"}
 if([Environment]::GetEnvironmentVariable('XYO_ATTEMPT_SYNTH_OUT','Process')-cne'original-sentinel' -or $null-ne[Environment]::GetEnvironmentVariable('XYO_ATTEMPT_SYNTH_INPUT','Process') -or $null-ne[Environment]::GetEnvironmentVariable('XYO_ATTEMPT_SYNTH_DIR','Process')){throw 'Owner environment not restored'}
 $paths=@()
 foreach($o in @($d,$e)){
  $intent=Get-Content -LiteralPath (Join-Path $o.attemptPath 'launch-intent.json') -Raw|ConvertFrom-Json
  $expected=Join-Path $o.attemptPath 'outputs\results\child.txt'
  if($intent.outputEnvs.XYO_ATTEMPT_SYNTH_OUT-cne$expected -or (Get-Content -LiteralPath $expected -Raw).Trim()-cne$expected){throw 'Child did not see exact unique path'}
  $receipt=Get-Content -LiteralPath $o.receipt -Raw|ConvertFrom-Json
  if((Get-FileHash -LiteralPath (Join-Path $o.attemptPath 'plan.json')).Hash-ne$receipt.planSha256){throw 'Plan mapping seal mismatch'}
  $paths+=$expected
 }
 if($paths[0]-eq$paths[1]){throw 'Output path reused'}
 $invalidPlan=Join-Path $dir 'QAAttemptPlan-Invalid.json'
 $invalid=Get-Content -LiteralPath (Join-Path $dir 'QAAttemptPlan-OutputFirst.json') -Raw|ConvertFrom-Json
 $invalid.outputEnvs.XYO_ATTEMPT_SYNTH_OUT='..\escape.txt'
 $invalid|ConvertTo-Json -Depth 8|Set-Content -LiteralPath $invalidPlan
 $invalidRefused=$false
 try{& $helper -Action Start -RunId invalid -LedgerRoot $ledger -Plan $invalidPlan|Out-Null}catch{if($_.Exception.Message-notmatch'Unsafe output path'){throw};$invalidRefused=$true}
 if(!$invalidRefused -or (Test-Path -LiteralPath (Join-Path $ledger 'invalid'))){throw 'Invalid output traversal not refused before registration'}
}finally{
 if($null-eq$oldOut){if(Test-Path -LiteralPath 'Env:XYO_ATTEMPT_SYNTH_OUT'){Remove-Item -LiteralPath 'Env:XYO_ATTEMPT_SYNTH_OUT'}}else{[Environment]::SetEnvironmentVariable('XYO_ATTEMPT_SYNTH_OUT',$oldOut,'Process')}
 if($null-eq$oldIn){if(Test-Path -LiteralPath 'Env:XYO_ATTEMPT_SYNTH_INPUT'){Remove-Item -LiteralPath 'Env:XYO_ATTEMPT_SYNTH_INPUT'}}else{[Environment]::SetEnvironmentVariable('XYO_ATTEMPT_SYNTH_INPUT',$oldIn,'Process')}
 if($null-eq$oldDir){if(Test-Path -LiteralPath 'Env:XYO_ATTEMPT_SYNTH_DIR'){Remove-Item -LiteralPath 'Env:XYO_ATTEMPT_SYNTH_DIR'}}else{[Environment]::SetEnvironmentVariable('XYO_ATTEMPT_SYNTH_DIR',$oldDir,'Process')}
}
$f=Run SplitGood;$g=Run SplitDuplicate;$h=Run SplitMissing;$j=Run SplitDisabled
if($f.status-ne'PASS' -or $g.status-ne'HOLD_TERMINAL' -or $h.status-ne'HOLD_TERMINAL' -or $j.status-ne'HOLD_TERMINAL'){throw "Split verdicts: $($f.status),$($g.status),$($h.status),$($j.status)"}
foreach($o in @($f,$g,$h,$j)){
 $r=Get-Content -LiteralPath $o.receipt -Raw|ConvertFrom-Json
 if($r.actualExitCode-ne0){throw "Split fixture did not execute successfully: $($o.reason)"}
}
$k=Run GroupedGood;$l=Run GroupedDuplicate;$m=Run GroupedMissingCompletion;$n=Run GroupedUnknownOutput;$o=Run GroupedDuplicateOutput;$z=Run GroupedBadList
if($k.status-ne'PASS' -or @(@($l,$m,$n,$o,$z)|Where-Object status -ne HOLD_TERMINAL).Count){throw 'Grouped parser synthetic negative/positive verdicts incorrect'}
foreach($row in @($k,$l,$m,$n,$o,$z)){
 $r=Get-Content -LiteralPath $row.receipt -Raw|ConvertFrom-Json
 if($r.actualExitCode-ne0){throw "Grouped fixture did not execute: $($row.reason)"}
}
$invalidGroupedPlan=Join-Path $dir 'QAAttemptPlan-GroupedInvalid.json'
$invalidGrouped=Get-Content -LiteralPath (Join-Path $dir 'QAAttemptPlan-GroupedGood.json') -Raw|ConvertFrom-Json
$invalidGrouped.arguments=$invalidGrouped.arguments.Replace('--test-threads=4','--test-threads=5')
$invalidGrouped|ConvertTo-Json -Depth 8|Set-Content -LiteralPath $invalidGroupedPlan
$invalidGroupedRefused=$false
try{& $helper -Action Start -RunId invalid-grouped -LedgerRoot $ledger -Plan $invalidGroupedPlan|Out-Null}catch{if($_.Exception.Message-notmatch'Grouped output requires'){throw};$invalidGroupedRefused=$true}
if(!$invalidGroupedRefused -or (Test-Path -LiteralPath (Join-Path $ledger 'invalid-grouped'))){throw 'Invalid group thread count not rejected prelaunch'}
[pscustomobject]@{groupedAttempts=@($k,$l,$m,$n,$o,$z);invalidGroupedRefused=$invalidGroupedRefused;splitAttempts=@($f,$g,$h,$j);outputAttempts=@($d,$e);outputPaths=$paths;invalidOutputRefused=$invalidRefused;live=$liveStatus;liveRefused=$liveRefused;changedHash=$changed[0];synthetic='PASS';artifactRoot=$dir;attempts=@($a,$b,$c);stale=$staleStatus;refused=$refused}|ConvertTo-Json -Depth 8






