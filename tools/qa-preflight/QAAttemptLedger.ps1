[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('Start','Reconcile')][string]$Action,
 [Parameter(Mandatory)][ValidatePattern('^[a-zA-Z0-9][a-zA-Z0-9_-]{0,79}$')][string]$RunId,
 [string]$Plan,
 [string]$LedgerRoot
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
$workspace=(Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
if(!$LedgerRoot){$LedgerRoot=Join-Path $workspace 'qa\QAAttemptLedger'}
function CheckedPath([string]$Path,[bool]$Exists=$true) {
 $p=[IO.Path]::GetFullPath($Path)
 if(!$p.StartsWith($workspace+'\',[StringComparison]::OrdinalIgnoreCase)){throw "Outside project: $p"}
 $cursor=$p
 while($cursor){
  if(Test-Path -LiteralPath $cursor){
   $item=Get-Item -LiteralPath $cursor -Force
   if($item.Attributes -band [IO.FileAttributes]::ReparsePoint){throw "Reparse point: $cursor"}
  }
  $parent=[IO.Path]::GetDirectoryName($cursor)
  if(!$parent -or $parent-eq$cursor){break};$cursor=$parent
 }
 if($Exists -and !(Test-Path -LiteralPath $p)){throw "Missing: $p"}
 return $p
}
function Hash([string]$p){ (Get-FileHash -LiteralPath (CheckedPath $p) -Algorithm SHA256).Hash }
function Write-NewJson([string]$Path,$Value){
 $p=CheckedPath $Path $false
 $tmp=$p+'.'+[Guid]::NewGuid().ToString('N')+'.tmp'
 $bytes=[Text.UTF8Encoding]::new($false).GetBytes(($Value|ConvertTo-Json -Depth 16))
 $s=[IO.File]::Open($tmp,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
 try{$s.Write($bytes,0,$bytes.Length);$s.Flush($true)}finally{$s.Dispose()}
 [IO.File]::Move($tmp,$p)
}
function Read-Json([string]$p){ Get-Content -LiteralPath (CheckedPath $p) -Raw | ConvertFrom-Json }
function Identity($process){
 [ordered]@{pid=$process.Id;startTicks=$process.StartTime.ToUniversalTime().Ticks.ToString();name=$process.ProcessName}
}
function Live($identity){
 if(!$identity){return 'Unknown'}
 $process=Get-Process -Id ([int]$identity.pid) -ErrorAction SilentlyContinue
 if(!$process){return 'Dead'}
 try{if($process.StartTime.ToUniversalTime().Ticks.ToString()-ceq[string]$identity.startTicks){return 'Live'};return 'Reused'}catch{return 'Unknown'}
}
function OutputRelative([string]$relative){
 if(!$relative -or $relative.Length-gt180 -or $relative -notmatch '^[A-Za-z0-9_.-]+(?:[\\/][A-Za-z0-9_.-]+)*$'){throw "Unsafe output relative path: $relative"}
 $parts=@($relative -split '[\\/]')
 foreach($part in $parts){
  if($part-eq'.' -or $part-eq'..' -or $part.EndsWith('.') -or $part -match '^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\.|$)'){throw "Unsafe output path segment: $part"}
 }
 return ($parts -join '\')
}
function OutputLayout($plan,[string]$attemptDir){
 $envs=[ordered]@{};$dirs=[Collections.Generic.List[string]]::new();$copies=[Collections.Generic.List[object]]::new()
 $seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
 $outputRoot=if($attemptDir){CheckedPath (Join-Path $attemptDir 'outputs') $false}else{$null}
 if($plan.PSObject.Properties['outputEnvs']){
  if($null-eq$plan.outputEnvs -or $plan.outputEnvs -isnot [pscustomobject]){throw 'outputEnvs must be a JSON object'}
  foreach($entry in $plan.outputEnvs.PSObject.Properties){
   if($entry.Name-cnotmatch '^XYO_[A-Z0-9_]{1,100}$' -or $entry.Value-isnot[string]){throw "Invalid output environment mapping: $($entry.Name)"}
   $relative=OutputRelative $entry.Value
   if(!$seen.Add($relative)){throw "Duplicate output path: $relative"}
   $envs[$entry.Name]=if($outputRoot){CheckedPath (Join-Path $outputRoot $relative) $false}else{$relative}
  }
 }
 $seen.Clear()
 if($plan.PSObject.Properties['preparedDirectories']){
  foreach($entry in @($plan.preparedDirectories)){
   if($entry-isnot[string]){throw 'preparedDirectories must contain relative strings'}
   $relative=OutputRelative $entry
   if(!$seen.Add($relative)){throw "Duplicate prepared directory: $relative"}
   $dirs.Add($(if($outputRoot){CheckedPath (Join-Path $outputRoot $relative) $false}else{$relative}))
  }
 }
 if($plan.PSObject.Properties['sealedCopies']){
  foreach($entry in @($plan.sealedCopies)){
   if($entry.destination-isnot[string] -or $entry.sha256-notmatch'^[0-9A-Fa-f]{64}$' -or (Hash $entry.path)-ne$entry.sha256){throw 'Invalid sealed copy input'}
   $relative=OutputRelative $entry.destination
   if(!$seen.Add($relative)){throw "Duplicate prepared destination: $relative"}
   $copies.Add([pscustomobject]@{source=(CheckedPath $entry.path);sha256=$entry.sha256;destination=$(if($outputRoot){CheckedPath (Join-Path $outputRoot $relative) $false}else{$relative})})
  }
 }
 [pscustomobject]@{root=$outputRoot;envs=$envs;directories=$dirs;copies=$copies}
}
function Prepare-Outputs($layout,$guards){
 if(!$layout.envs.Count -and !$layout.directories.Count -and !$layout.copies.Count){return}
 if(Test-Path -LiteralPath $layout.root){throw 'Attempt output root already exists'}
 foreach($path in @($layout.envs.Values)+@($layout.directories)+@($layout.copies|ForEach-Object destination)){
  if(Test-Path -LiteralPath $path){throw "Output path already exists: $path"}
 }
 $null=New-Item -ItemType Directory -Path $layout.root
 foreach($path in $layout.directories){$null=New-Item -ItemType Directory -Path $path -Force; $null=CheckedPath $path}
 foreach($item in $layout.copies){
  $guards.Add([IO.File]::Open($item.source,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read))
  if((Hash $item.source)-ne$item.sha256){throw 'Sealed copy source changed'}
  $null=New-Item -ItemType Directory -Path ([IO.Path]::GetDirectoryName($item.destination)) -Force
  $null=CheckedPath $item.destination $false
  [IO.File]::Copy($item.source,$item.destination,$false)
  $guards.Add([IO.File]::Open($item.destination,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read))
  if((Hash $item.destination)-ne$item.sha256){throw 'Sealed output copy hash mismatch'}
 }
}
function Assert-OutputBinding($plan,[string]$directory,$intent){
 $layout=OutputLayout $plan $directory
 if($layout.envs.Count -or $layout.directories.Count -or $layout.copies.Count){
  if(!$intent.PSObject.Properties['outputEnvs']){throw 'Missing launch output environment binding'}
  $actual=@($intent.outputEnvs.PSObject.Properties)
  if($actual.Count-ne$layout.envs.Count){throw 'Output environment binding count mismatch'}
  foreach($entry in $actual){if(!$layout.envs.Contains($entry.Name) -or $layout.envs[$entry.Name]-cne$entry.Value){throw 'Output environment binding mismatch'}}
  foreach($path in $layout.directories){if(!(Get-Item -LiteralPath (CheckedPath $path)).PSIsContainer){throw 'Prepared directory missing'}}
  foreach($item in $layout.copies){if((Hash $item.destination)-ne$item.sha256){throw 'Sealed output copy changed'}}
  foreach($path in $layout.envs.Values){$null=CheckedPath $path $false}
 }
}
function Assert-Plan($p){
 if($p.schema-ne1 -or $p.expectedCount-lt1 -or $p.expectedCount-gt100000){throw 'Bad plan schema/count'}
 foreach($key in @('runtime','test','datasetMap','sourceMap','testList')){
  $a=$p.$key
  if($a.sha256-notmatch'^[0-9A-Fa-f]{64}$' -or (Hash $a.path)-ne$a.sha256){throw "Plan hash mismatch: $key"}
 }
 $null=OutputLayout $p $null
 $null=Is-GroupedLibtestPlan $p
 $cwd=CheckedPath $p.workingDirectory
 if(!(Get-Item -LiteralPath $cwd).PSIsContainer){throw 'Working directory not a directory'}
 $names=@(Get-Content -LiteralPath (CheckedPath $p.testList.path)|Where-Object {$_ -cmatch ': test$'}|ForEach-Object {$_ -creplace ': test$',''})
 $set=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
 foreach($n in $names){if(!$n -or !$set.Add($n)){throw 'Duplicate/empty planned test name'}}
 if($names.Count-ne$p.expectedCount){throw "Planned names $($names.Count) != $($p.expectedCount)"}
 return ,$set
}
function Is-SplitLibtestPlan($p){
 $args=[string]$p.arguments
 $threads=@([regex]::Matches($args,'(?<!\S)--test-threads(?:=|\s+)\S+'))
 # Only an explicitly single-threaded, non-quiet nocapture run can use
 # adjacent diagnostic rows + a standalone final status.
 return ($threads.Count-eq1 -and $threads[0].Value-cmatch '^--test-threads(?:=|\s+)1$' -and
  $args-cmatch '(?<!\S)--(?:nocapture|no-capture)(?!\S)' -and
  $args-cnotmatch '(?<!\S)(?:--quiet|-q)(?!\S)')
}
function Read-ExactTestNames($lines,$names,[bool]$allowSplit){
 $seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
 $pending=$null
 foreach($line in $lines){
  if($line -cmatch '^test (.+?) \.\.\. (.*)$'){
   $name=$Matches[1];$result=$Matches[2]
   if($null-ne$pending){throw "Uncompleted test before new test header: $pending"}
   if(!$names.Contains($name) -or $seen.Contains($name)){throw "Unexpected/duplicate test: $line"}
   if($result-ceq'ok'){
    $null=$seen.Add($name)
   }elseif($allowSplit -and $result -notmatch '^(?:failed|ignored|bench|measured)(?:\s|,|:|$)'){
    $pending=$name
   }else{throw "Unexpected/non-ok test: $line"}
   continue
  }
  if($line-ceq'ok'){
   if(!$allowSplit -or $null-eq$pending -or !$seen.Add($pending)){throw "Orphan/duplicate standalone test result: $line"}
   $pending=$null;continue
  }
  if($null-ne$pending -and ($line -match '^(?:FAILED|ignored|bench|measured)(?:\s|,|:|$)' -or $line -cmatch '^(?:running [0-9]+ tests?|test result:)')){
   throw "Non-ok/missing standalone completion: $pending"
  }
 }
 if($null-ne$pending){throw "Uncompleted split test: $pending"}
 return ,$seen
}
function Is-GroupedLibtestPlan($p){
 $arguments=[string]$p.arguments
 if($arguments-cnotmatch '(?<!\S)--show-output(?!\S)'){return $false}
 $threads=@([regex]::Matches($arguments,'(?<!\S)--test-threads(?:=|\s+)\S+'))
 if($threads.Count-ne1 -or $threads[0].Value-cnotmatch '^--test-threads(?:=|\s+)[1-4]$' -or
    $arguments-cmatch '(?<!\S)--(?:nocapture|no-capture)(?!\S)' -or
    $arguments-cmatch '(?<!\S)(?:--quiet|-q)(?!\S)' -or
    $arguments-cmatch '(?<!\S)--format(?:=|\s+)(?:terse|json|junit)(?!\S)'){
  throw 'Grouped output requires explicit 1..4 threads, ordinary captured output, and non-quiet pretty format'
 }
 return $true
}
function Read-GroupedTestNames($lines,$names){
 $runIndices=@();$summaryIndices=@();$groupIndices=@()
 for($i=0;$i-lt$lines.Count;$i++){
  if($lines[$i]-cmatch '^running [0-9]+ tests?$'){$runIndices+=,$i}
  if($lines[$i]-cmatch '^test result:'){$summaryIndices+=,$i}
  if($lines[$i]-ceq'successes:'){$groupIndices+=,$i}
 }
 if($runIndices.Count-ne1 -or $summaryIndices.Count-ne1 -or $runIndices[0]-ge$summaryIndices[0]){throw 'Grouped run/summary order invalid'}
 $begin=$runIndices[0];$end=$summaryIndices[0]
 if($groupIndices.Count-notin@(0,2)){throw 'Unexpected grouped successes-section count'}
 if($groupIndices.Count-eq2 -and !($begin-lt$groupIndices[0] -and $groupIndices[0]-lt$groupIndices[1] -and $groupIndices[1]-lt$end)){throw 'Grouped successes-section order invalid'}
 $completionEnd=if($groupIndices.Count-eq2){$groupIndices[0]}else{$end}
 $completionRows=@()
 for($i=$begin+1;$i-lt$completionEnd;$i++){
  $line=$lines[$i]
  if(!$line.Trim()){continue}
  if($line-cmatch '^test (.+?) \.\.\. (.*)$'){$completionRows+=,$line;continue}
  if($line-cmatch '^test (.+) has been running for over [0-9]+ seconds$' -and $names.Contains($Matches[1])){continue}
  throw "Unexpected uncaptured row in grouped completion block: $line"
 }
 $seen=Read-ExactTestNames $completionRows $names $false
 # Captured diagnostic output is never parsed as a harness completion.
 if($groupIndices.Count-eq2){
  $groups=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
  $current=$null
  for($i=$groupIndices[0]+1;$i-lt$groupIndices[1];$i++){
   $line=$lines[$i]
   if($line-cmatch '^---- (.+) stdout ----$'){
    $current=$Matches[1]
    if(!$seen.Contains($current) -or !$groups.Add($current)){throw "Unknown/duplicate captured stdout group: $current"}
   }elseif($null-eq$current -and $line.Trim()){throw 'Captured text outside named stdout group'}
  }
  $listed=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
  for($i=$groupIndices[1]+1;$i-lt$end;$i++){
   $line=$lines[$i]
   if(!$line.Trim()){continue}
   if($line-cnotmatch '^    (.+)$'){throw "Invalid grouped success name: $line"}
   $name=$Matches[1]
   if(!$seen.Contains($name) -or !$listed.Add($name)){throw "Unknown/duplicate grouped success name: $name"}
  }
  foreach($name in $groups){if(!$listed.Contains($name)){throw "Captured group absent from grouped successes: $name"}}
  if($listed.Count-ne$seen.Count -and $listed.Count-ne$groups.Count){throw 'Grouped successes names incomplete/inconsistent'}
 }
 return ,$seen
}
function Assert-Complete($p,[string]$stdout,[int]$exitCode){
 if($exitCode-ne0){throw "Actual exit $exitCode (nonzero)"}
 $names=Assert-Plan $p
 $lines=@(Get-Content -LiteralPath (CheckedPath $stdout))
 $running=@($lines|Where-Object {$_ -cmatch '^running [0-9]+ tests?$'})
 $summaries=@($lines|Where-Object {$_ -cmatch '^test result:'})
 if($running.Count-ne1 -or $running[0]-cnotmatch "^running $($p.expectedCount) tests?$"){throw 'Actual running count missing/mismatch'}
 $seen=if(Is-GroupedLibtestPlan $p){Read-GroupedTestNames $lines $names}else{Read-ExactTestNames $lines $names (Is-SplitLibtestPlan $p)}
 if($seen.Count-ne$p.expectedCount){throw "Actual completed names $($seen.Count) != $($p.expectedCount)"}
 if($summaries.Count-ne1 -or $summaries[0]-cnotmatch "^test result: ok\. $($p.expectedCount) passed; 0 failed; 0 ignored; 0 measured; 0 filtered out(?:;|$)"){throw 'Actual final test summary incomplete/mismatch'}
 return $seen.Count
}
function Status([string]$dir){
 $dir=CheckedPath $dir
 $ownerFile=Join-Path $dir 'owner.json';$childFile=Join-Path $dir 'child.json';$receiptFile=Join-Path $dir 'receipt.json'
 $state='HOLD_UNCERTAIN';$ownerStatus='Unknown';$childStatus='Unknown';$reason='No durable launch owner'
 if(Test-Path -LiteralPath $ownerFile){$ownerStatus=Live (Read-Json $ownerFile).owner}
 if(Test-Path -LiteralPath $childFile){$childStatus=Live (Read-Json $childFile).child}
 if(Test-Path -LiteralPath $receiptFile){
  try{
   $r=Read-Json $receiptFile;$o=Read-Json $ownerFile
   if($r.runId-cne$RunId -or $r.attemptId-cne(Split-Path $dir -Leaf) -or $r.planSha256-ne$o.planSha256){throw 'Receipt binding mismatch'}
   if($r.status-ceq'PASS'){
    $planFile=Join-Path $dir 'plan.json'
    if((Hash $planFile)-ne$r.planSha256 -or (Hash $ownerFile)-ne$r.ownerSha256 -or (Hash $childFile)-ne$r.childSha256 -or (Hash (Join-Path $dir 'launch-intent.json'))-ne$r.launchIntentSha256 -or (Hash (Join-Path $dir 'stdout.txt'))-ne$r.stdoutSha256 -or (Hash (Join-Path $dir 'stderr.txt'))-ne$r.stderrSha256){throw 'Plan/process binding/log hash changed'}
    $sealed=Read-Json $planFile
    foreach($key in @('runtime','test','datasetMap','sourceMap','testList')){if($r.($key+'Sha256')-ne$sealed.$key.sha256){throw 'Artifact receipt binding mismatch'}}
    Assert-OutputBinding $sealed $dir (Read-Json (Join-Path $dir 'launch-intent.json'))
    $actual=Assert-Complete $sealed (Join-Path $dir 'stdout.txt') ([int]$r.actualExitCode)
    if($actual-ne$r.completedCount -or $childStatus -in @('Live','Unknown')){throw 'Receipt count/child state mismatch'}
    $state='PASS';$reason='Verified immutable receipt and exact complete names'
   }elseif($r.status-ceq'HOLD' -and $r.actualExitCode-ne$null -and $childStatus -in @('Dead','Reused')){$state='HOLD_TERMINAL';$reason=$r.reason}
   else{$reason='Receipt does not establish a confirmed child exit'}
  }catch{$reason=$_.Exception.Message}
 }elseif($ownerStatus-eq'Live' -or $childStatus-eq'Live'){$state='RUNNING';$reason='Owner or child identity remains live'}
 else{$reason='No terminal receipt: cannot establish actual process exit; do not relaunch'}
 [pscustomobject]@{runId=$RunId;attemptPath=$dir;status=$state;owner=$ownerStatus;child=$childStatus;reason=$reason;receipt=$receiptFile}
}
$base=CheckedPath $LedgerRoot $false
$run=CheckedPath (Join-Path $base $RunId) $false
if($Action-eq'Reconcile'){
 if(Test-Path -LiteralPath $run){Get-ChildItem -LiteralPath $run -Directory | ForEach-Object {Status $_.FullName}}
 return
}
if(!$Plan){throw 'Start requires -Plan'}
$planPath=CheckedPath $Plan
$planHash=Hash $planPath
$spec=Read-Json $planPath
$null=Assert-Plan $spec
$mutexKey=[Convert]::ToBase64String([Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($run.ToUpperInvariant()))).Replace('/','_').Replace('+','-').TrimEnd('=')
$mutex=[Threading.Mutex]::new($false,'Global\QAAttempt-'+$mutexKey)
$acquired=$false
try{
 try{$acquired=$mutex.WaitOne(0)}catch [Threading.AbandonedMutexException]{$acquired=$true}
 if(!$acquired){throw 'Another registration is in progress; reconcile before retry'}
 if(Test-Path -LiteralPath $run){
  foreach($previous in Get-ChildItem -LiteralPath (CheckedPath $run) -Directory){
   $s=Status $previous.FullName
   if($s.status -in @('RUNNING','HOLD_UNCERTAIN')){throw "Refusing relaunch: $($s.status) $($s.attemptPath): $($s.reason)"}
  }
 }else{$null=New-Item -ItemType Directory -Path $run -Force}
 $attempt=[Guid]::NewGuid().ToString('N')
 $dir=CheckedPath (Join-Path $run $attempt) $false
 $null=New-Item -ItemType Directory -Path $dir
 $copy=Join-Path $dir 'plan.json'
 [IO.File]::Copy($planPath,$copy,$false)
 if((Hash $copy)-ne$planHash){throw 'Plan changed during registration'}
 Write-NewJson (Join-Path $dir 'owner.json') ([ordered]@{runId=$RunId;attemptId=$attempt;planSha256=$planHash;owner=(Identity (Get-Process -Id $PID));launchedUtc=[DateTime]::UtcNow.ToString('o')})
}finally{if($acquired){$mutex.ReleaseMutex()};$mutex.Dispose()}
$stdout=Join-Path $dir 'stdout.txt';$stderr=Join-Path $dir 'stderr.txt'
$exitCode=$null;$count=0;$status='HOLD';$reason='No actual child exit'
$guards=[Collections.Generic.List[IO.FileStream]]::new()
try{
try{
 foreach($key in @('runtime','test','datasetMap','sourceMap','testList')){$guards.Add([IO.File]::Open((CheckedPath $spec.$key.path),[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read))}
 foreach($path in @($planPath,$copy)){$guards.Add([IO.File]::Open((CheckedPath $path),[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read))}
 $null=Assert-Plan $spec
 $layout=OutputLayout $spec $dir
 Prepare-Outputs $layout $guards
 Write-NewJson (Join-Path $dir 'launch-intent.json') ([ordered]@{testPath=$spec.test.path;testSha256=$spec.test.sha256;arguments=$spec.arguments;outputEnvs=$layout.envs;recordedUtc=[DateTime]::UtcNow.ToString('o')})
 $savedEnv=[ordered]@{}
 try{
  foreach($name in $layout.envs.Keys){$savedEnv[$name]=[Environment]::GetEnvironmentVariable($name,'Process');[Environment]::SetEnvironmentVariable($name,$layout.envs[$name],'Process')}
  $process=Start-Process -FilePath (CheckedPath $spec.test.path) -ArgumentList ([string]$spec.arguments) -WorkingDirectory (CheckedPath $spec.workingDirectory) -WindowStyle Hidden -RedirectStandardOutput $stdout -RedirectStandardError $stderr -PassThru
 }finally{foreach($name in $savedEnv.Keys){if($null-eq$savedEnv[$name]){if(Test-Path -LiteralPath ('Env:'+$name)){Remove-Item -LiteralPath ('Env:'+$name)}}else{[Environment]::SetEnvironmentVariable($name,$savedEnv[$name],'Process')}}}
 Write-NewJson (Join-Path $dir 'child.json') ([ordered]@{child=(Identity $process);recordedUtc=[DateTime]::UtcNow.ToString('o')})
 $process.WaitForExit()
 if($null-eq$process.ExitCode){throw 'Missing actual process exit code'}
 $exitCode=[int]$process.ExitCode
 if((Hash $copy)-ne$planHash -or (Hash $planPath)-ne$planHash){throw 'Original/copy plan hash changed'}
 Assert-OutputBinding $spec $dir (Read-Json (Join-Path $dir 'launch-intent.json'))
 $count=Assert-Complete $spec $stdout $exitCode
 $status='PASS';$reason='Actual exit 0 and exact complete planned test names'
}catch{$reason=$_.Exception.Message}
$outHash=$null;$errHash=$null
if(Test-Path -LiteralPath $stdout){$outHash=Hash $stdout}
if(Test-Path -LiteralPath $stderr){$errHash=Hash $stderr}
$ownerHash=Hash (Join-Path $dir 'owner.json');$childHash=$null;$intentHash=$null
if(Test-Path -LiteralPath (Join-Path $dir 'child.json')){$childHash=Hash (Join-Path $dir 'child.json')}
if(Test-Path -LiteralPath (Join-Path $dir 'launch-intent.json')){$intentHash=Hash (Join-Path $dir 'launch-intent.json')}
Write-NewJson (Join-Path $dir 'receipt.json') ([ordered]@{runId=$RunId;attemptId=$attempt;planSha256=$planHash;ownerSha256=$ownerHash;childSha256=$childHash;launchIntentSha256=$intentHash;runtimeSha256=$spec.runtime.sha256;testSha256=$spec.test.sha256;datasetMapSha256=$spec.datasetMap.sha256;sourceMapSha256=$spec.sourceMap.sha256;testListSha256=$spec.testList.sha256;expectedCount=$spec.expectedCount;completedCount=$count;actualExitCode=$exitCode;stdoutSha256=$outHash;stderrSha256=$errHash;status=$status;reason=$reason;completedUtc=[DateTime]::UtcNow.ToString('o')})
Status $dir
}finally{foreach($guard in $guards){$guard.Dispose()}}





