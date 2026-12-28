param(
 [Parameter(Mandatory)][string]$ReviewedPlan,
 [switch]$Apply,
 [ValidateRange(1,3)][int]$MaxFolders=1,
 [ValidateRange(1,4)][int]$MaxLogicalGiB=2
)
$ErrorActionPreference='Stop'
$root=(Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$qa=(Resolve-Path (Join-Path $root 'qa')).Path
$archive=(Resolve-Path (Join-Path $root 'qa-completed-archive')).Path
$lock=[Threading.Mutex]::new($false,'Local\MinecraftRustCompletedCleanup')
if(!$lock.WaitOne(1000)){throw 'Maintenance already active'}
try{
 if(Get-Process xyocraft2641,AshenWilds,rustc,cargo -EA SilentlyContinue){throw 'No maintenance while game or compiler is active'}
 $plan=Get-Content -LiteralPath $ReviewedPlan -Raw|ConvertFrom-Json
 if($plan.schemaVersion-ne1-or@($plan.folders).Count-lt1-or@($plan.folders).Count-gt$MaxFolders){throw 'Explicit bounded reviewed plan required'}
 $contract=gc "$root\xyolauncher-native.json" -Raw|ConvertFrom-Json
 $records=@{};foreach($prop in $contract.PSObject.Properties){if($prop.Value.checkpoint-and$prop.Value.verifiedExeSha256){$records[$prop.Value.checkpoint]=$prop.Value.verifiedExeSha256}}
 $approvals=@(Get-ChildItem "$qa\visual-checkpoint-approvals" -File -Filter '*-dev.json'|%{gc $_.FullName -Raw|ConvertFrom-Json}|?{$_.status-eq'PASS'-and$_.actualRuntimePassed-and$_.sourceOraclePassed-and$_.fullRegressionPassed})
 $keep=@($approvals|sort{[version]($_.checkpoint -replace '-dev$','')} -Descending|select -First 2|% checkpoint)
 $closedOwners=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
 foreach($a in $approvals){foreach($e in @($a.runtimeImages)+@($a.fullRegressionEvidence)+@($a.reviewerReport)){if($e.path -match '^qa[\\/](milestone-[^\\/]+)'){[void]$closedOwners.Add($Matches[1])}}}
 $pending=[Collections.Generic.List[string]]::new()
 function Add-ReferenceIndex([string]$dir,[switch]$Recurse){
  if(!(Test-Path -LiteralPath $dir -PathType Container)){return}
  $list=if($Recurse){Get-ChildItem -LiteralPath $dir -File -Recurse -Include *.rs,*.ps1,*.py,*.java,*manifest*.json,*fixture*.json,*.args}else{Get-ChildItem -LiteralPath $dir -File|?{$_.Extension-in'.rs','.ps1','.py','.java','.json','.args'}}
  foreach($f in $list){if($f.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)){throw "Uncertain reference path $($f.FullName)"};if($f.Length-gt16MB){throw "Reference too large for bounded scan $($f.FullName)"};$pending.Add([IO.File]::ReadAllText($f.FullName))}
 }
 Add-ReferenceIndex "$root\src" -Recurse
 # Tools scan excludes generated receipts and this explicit archive index; only executable source/scripts.
 foreach($f in Get-ChildItem "$root\tools" -Recurse -File -Include *.rs,*.ps1,*.py){if($f.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)-or$f.Length-gt16MB){throw 'Uncertain tool reference'};$pending.Add([IO.File]::ReadAllText($f.FullName))}
 foreach($d in Get-ChildItem -LiteralPath $qa -Directory){
  if($d.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)){throw "Uncertain QA root reference $($d.Name)"}
  if($d.Name-in'visual-checkpoint-approvals','discord-devlog-events'){continue}
  if(!$closedOwners.Contains($d.Name)){Add-ReferenceIndex $d.FullName}
  foreach($child in 'native-run\src','dry-run\src'){Add-ReferenceIndex (Join-Path $d.FullName $child) -Recurse}
 }
 $proc=@(Get-CimInstance Win32_Process|?{$_.ProcessId-ne$PID-and$_.CommandLine})
 $jobs=[Collections.Generic.List[object]]::new();$total=0L
 foreach($e in $plan.folders){
  $name=[string]$e.folder;$cp=[string]$e.checkpoint
  if($name-notmatch'^milestone-\d+dev-[A-Za-z0-9-]+-focused$'-or$name-match'reference|rollback|migration|source-data|fixture|oracle|prestage$'-or$cp-in$keep){throw "Not an old bounded QA output: $name"}
  $source=(Resolve-Path -LiteralPath (Join-Path $qa $name)).Path
  if($source-ne(Join-Path $qa $name)-or(Get-Item -LiteralPath $source).Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)-or(Get-ChildItem -LiteralPath $source -Recurse -Attributes ReparsePoint)){throw 'Scope/reparse guard'}
  if(@($pending|?{$_.IndexOf($name,[StringComparison]::OrdinalIgnoreCase)-ge0}).Count-or@($proc|?{$_.CommandLine.IndexOf($name,[StringComparison]::OrdinalIgnoreCase)-ge0}).Count){throw "Pending reference/process: $name"}
  $a=@($approvals|? checkpoint -eq $cp);if($a.Count-ne1){throw "Exact approval not found: $cp"};$a=$a[0]
  if($a.candidateSha256-ne$e.candidateSha256-or$records[$cp]-ne$a.candidateSha256){throw 'Canonical contract mismatch'}
  if(!(@($a.runtimeImages)+@($a.fullRegressionEvidence)|?{$_.path -match ('^qa[\\/]'+[regex]::Escape($name)+'[\\/]')})){throw 'Folder not owned by exact published actual evidence'}
  $dotpath="$root\tools\cleanup-completed\dot-deliveries\$cp.json";$gitpath="$root\tools\git-checkpoint\receipts\$cp.json"
  $dot=gc $dotpath -Raw|ConvertFrom-Json;$git=gc $gitpath -Raw|ConvertFrom-Json
  $dpaths=@("C:\Users\user\AppData\Local\MinecraftRustDevlog\ledger\1585292807156015214-native-26.4.1-$cp.json","C:\Users\user\AppData\Local\MinecraftRustDevlog\ledger\1585292807156015214-$cp.json")|?{Test-Path -LiteralPath $_}
  if(@($dpaths).Count-ne1){throw 'Ambiguous/missing Discord receipt'}
  $dpath=$dpaths[0];$discord=gc $dpath -Raw|ConvertFrom-Json
  if(!$dot.dotDelivered-or$dot.candidateSha256-ne$a.candidateSha256-or$dot.discordMessageId-ne$discord.messageId-or$git.state-ne'pushed'-or$git.branch-ne'26.4.1'-or$git.verifiedExeSha256-ne$a.candidateSha256-or$discord.state-ne'sent'-or!$discord.receipt.imagesMatch-or!$discord.receipt.contentMatch){throw 'Publication receipts are not complete'}
  $files=@(Get-ChildItem -LiteralPath $source -File -Recurse|sort FullName);if(!$files.Count){throw 'Empty QA folder'}
  foreach($f in $files){if($f.Extension-notin'.bmp','.png','.tsv','.txt','.log','.xyo'){throw "Not isolated archive data: $($f.Name)"};if($f.Extension-eq'.xyo'-and$f.FullName.Substring($source.Length+1).Replace('\','/')-notin@($e.reviewedIsolatedQASaves)){throw "Save not explicitly identified as generated QA: $($f.Name)"}}
  $bytes=($files|Measure Length -Sum).Sum;$total+=$bytes;if($total-gt$MaxLogicalGiB*1GB){throw 'Logical-byte batch bound exceeded'}
  $jobs.Add([pscustomobject]@{name=$name;checkpoint=$cp;candidate=$a.candidateSha256;git=$git.commit;discord=$discord.messageId;dot=$dot.dotMessageId;source=$source;files=$files;bytes=$bytes;receiptSHA=(Get-FileHash $dpath).Hash})
 }
 $jobs|Select name,checkpoint,bytes,@{n='files';e={$_.files.Count}}|Format-Table -AutoSize
 if(!$Apply){return}
 (Get-Process -Id $PID).PriorityClass='BelowNormal';Add-Type -AssemblyName System.IO.Compression.FileSystem
 $out=Join-Path $archive 'verified-closed-qa-folders';New-Item -ItemType Directory -Path $out -Force|Out-Null
 foreach($job in $jobs){
  if(Get-Process xyocraft2641,AshenWilds,rustc,cargo -EA SilentlyContinue){throw 'Work resumed: stop maintenance safely'}
  $source=(Resolve-Path -LiteralPath $job.source).Path;if($source-ne(Join-Path $qa $job.name)){throw 'Scope changed'}
  $zip=Join-Path $out ($job.name+'.zip');$temp="$zip.pending";$index=Join-Path $out ($job.name+'.index.json')
  if((Test-Path $zip)-or(Test-Path $temp)-or(Test-Path $index)){throw 'Existing archive or partial; preserve for inspection'}
  $before=(Get-PSDrive D).Free;$dirsBefore=@(Get-ChildItem -LiteralPath $qa -Directory).Count
  $rows=@(foreach($f in $job.files){[ordered]@{path=$f.FullName.Substring($source.Length+1).Replace('\','/');bytes=$f.Length;sha256=(Get-FileHash -LiteralPath $f.FullName).Hash}})
  [IO.Compression.ZipFile]::CreateFromDirectory($source,$temp,[IO.Compression.CompressionLevel]::Fastest,$false)
  function Assert-Archive([string]$path,$entryRows){
   $z=[IO.Compression.ZipFile]::OpenRead($path)
   try{if($z.Entries.Count-ne$entryRows.Count-or@(Get-ChildItem -LiteralPath $source -Recurse -File).Count-ne$entryRows.Count){throw 'Entry count changed'};foreach($row in $entryRows){$f=(Resolve-Path -LiteralPath (Join-Path $source $row.path)).Path;if(!$f.StartsWith($source+'\',[StringComparison]::OrdinalIgnoreCase)-or(Get-Item -LiteralPath $f).Length-ne$row.bytes-or(Get-FileHash -LiteralPath $f).Hash-ne$row.sha256){throw 'Original file changed'};$e=$z.GetEntry($row.path);if(!$e-or$e.Length-ne$row.bytes){throw 'Archive entry differs'};$stream=$e.Open();try{$hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream))}finally{$stream.Dispose()};if($hash-ne$row.sha256){throw 'Archive entry SHA differs'}}}finally{$z.Dispose()}
  }
  Assert-Archive $temp $rows;Move-Item -LiteralPath $temp -Destination $zip
  $record=[ordered]@{schemaVersion=1;state='archive-verified-original-retained';sourceRelativePath="qa/$($job.name)";checkpoint=$job.checkpoint;candidateSha256=$job.candidate;gitCommit=$job.git;discordMessageId=$job.discord;discordReceiptSHA256=$job.receiptSHA;dotMessageId=$job.dot;archiveSha256=(Get-FileHash -LiteralPath $zip).Hash;archiveBytes=(Get-Item -LiteralPath $zip).Length;originalBytes=$job.bytes;originalFileCount=$rows.Count;files=$rows}
  $record|ConvertTo-Json -Depth 5|Set-Content -LiteralPath $index -Encoding utf8
  $read=gc -LiteralPath $index -Raw|ConvertFrom-Json;if($read.archiveSha256-ne(Get-FileHash -LiteralPath $zip).Hash-or$read.originalFileCount-ne$rows.Count){throw 'Archive index reread failed'}
  Assert-Archive $zip $read.files
  if(Get-Process xyocraft2641,AshenWilds,rustc,cargo -EA SilentlyContinue){throw 'Work resumed; original remains'}
  if(@(Get-CimInstance Win32_Process|?{$_.ProcessId-ne$PID-and$_.CommandLine-and$_.CommandLine.IndexOf($job.name,[StringComparison]::OrdinalIgnoreCase)-ge0}).Count){throw 'New live reference; original remains'}
  if((Resolve-Path -LiteralPath $source).Path-ne(Join-Path $qa $job.name)-or(Get-Item -LiteralPath $source).Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)-or(Get-ChildItem -LiteralPath $source -Recurse -Attributes ReparsePoint)){throw 'Scope changed; original remains'}
  Remove-Item -LiteralPath $source -Recurse -Force
  if(Test-Path -LiteralPath $source){throw 'Removal incomplete'}
  $after=(Get-PSDrive D).Free
  [ordered]@{state='original-retired-verified-lossless-archive';sourceRelativePath=$read.sourceRelativePath;archiveSha256=$read.archiveSha256;indexSha256=(Get-FileHash -LiteralPath $index).Hash;physicalNetDelta=$after-$before;freeBefore=$before;freeAfter=$after;qaDirsBefore=$dirsBefore;qaDirsAfter=@(Get-ChildItem -LiteralPath $qa -Directory).Count;utc=[DateTime]::UtcNow.ToString('o')}|ConvertTo-Json|Set-Content -LiteralPath (Join-Path $out ($job.name+'.retirement.json')) -Encoding utf8
 }
}finally{$lock.ReleaseMutex();$lock.Dispose()}
