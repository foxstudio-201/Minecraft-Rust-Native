param([switch]$Apply)
$ErrorActionPreference='Stop'
$root=(Resolve-Path 'D:\dev\26.4.1 Rust').Path;$qa=(Resolve-Path "$root\qa").Path
$archiveRoot="$root\qa-completed-archive";$receipt='C:\Users\user\AppData\Local\MinecraftRustDevlog\watcher-attempts'
$contract=Get-Content "$root\xyolauncher-native.json" -Raw|ConvertFrom-Json;$records=@{};foreach($p in $contract.PSObject.Properties){if($p.Value.checkpoint -and $p.Value.verifiedExeSha256){$records[$p.Value.checkpoint]=$p.Value.verifiedExeSha256}}
$receipts=@{};foreach($f in Get-ChildItem -LiteralPath $receipt -File -Filter '*native-26.4.1-*-dev.json'){try{$r=Get-Content -LiteralPath $f.FullName -Raw|ConvertFrom-Json;if($r.state -eq 'sent' -and $r.receipt.imagesMatch -and $r.receipt.contentMatch -and $r.messageId -and $r.checkpoint -match '^native-26\.4\.1-(.+-dev)$'){$receipts[$Matches[1]]=$r}}catch{}}
$latest=@($records.Keys|?{$receipts.ContainsKey($_)}|Sort-Object { [version]($_.Replace('-dev','')) } -Descending|Select -First 2)
$dirs=Get-ChildItem -LiteralPath $qa -Directory
$processes=Get-CimInstance Win32_Process|?{$_.CommandLine}|%{$_.CommandLine}
$pendingText=[Text.StringBuilder]::new()
foreach($d in $dirs){$name=$d.Name;$isOutput=Test-Path -LiteralPath "$($d.FullName)\data-final";$verified=$false;if($name -match '^milestone-(\d+)dev(?:-|$)'){$n=[int]$Matches[1];$cp="$([math]::Floor($n/10)).$($n%10)-dev";$verified=$records.ContainsKey($cp) -and $receipts.ContainsKey($cp)};if($isOutput -and $verified){continue};$completed=$verified -and !($processes|?{$_.IndexOf($d.FullName,[StringComparison]::OrdinalIgnoreCase) -ge 0});foreach($f in Get-ChildItem -LiteralPath $d.FullName -File|?{$_.Extension -in '.java','.args','.rs' -or (!$completed -and $_.Extension -eq '.ps1')}){[void]$pendingText.AppendLine([IO.File]::ReadAllText($f.FullName))};if(!$completed -and (Test-Path -LiteralPath "$($d.FullName)\dry-run\src")){foreach($f in Get-ChildItem -LiteralPath "$($d.FullName)\dry-run\src" -File -Filter '*.rs'){[void]$pendingText.AppendLine([IO.File]::ReadAllText($f.FullName))}}}
foreach($f in Get-ChildItem -LiteralPath "$root\src" -File -Filter '*.rs'){[void]$pendingText.AppendLine([IO.File]::ReadAllText($f.FullName))}
$pending=$pendingText.ToString()
$protected=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
foreach($d in $dirs){$f="$($d.FullName)\checkpoint-manifest.json";if(!(Test-Path -LiteralPath $f)){continue};try{$m=Get-Content -LiteralPath $f -Raw|ConvertFrom-Json;foreach($a in $m.attachments){if($a.path){[void]$protected.Add($a.path.Replace('/','\'))}}}catch{}}
$before=(Get-PSDrive D).Free;$beforeCount=$dirs.Count;$plans=[Collections.Generic.List[object]]::new()
foreach($d in $dirs){
 $name=$d.Name;if($name -notmatch '^milestone-(\d+)dev(?:-|$)'){continue};$n=[int]$Matches[1];$cp="$([math]::Floor($n/10)).$($n%10)-dev"
 if(!$records.ContainsKey($cp) -or !$receipts.ContainsKey($cp) -or $latest -contains $cp){continue};$dotPath="$root\tools\cleanup-completed\dot-deliveries\$cp.json";$gitPath="$root\tools\git-checkpoint\receipts\$cp.json";$approvalPath="$qa\visual-checkpoint-approvals\$cp.json";if(!(Test-Path $dotPath) -or !(Test-Path $gitPath) -or !(Test-Path $approvalPath)){continue};$dot=gc $dotPath -Raw|ConvertFrom-Json;$git=gc $gitPath -Raw|ConvertFrom-Json;$app=gc $approvalPath -Raw|ConvertFrom-Json;if(!$dot.dotDelivered -or $git.state -ne "pushed" -or $app.status -ne "PASS" -or $records[$cp] -ne $dot.candidateSha256 -or $dot.candidateSha256 -ne $git.verifiedExeSha256 -or $dot.candidateSha256 -ne $app.candidateSha256){continue}
 if($name -match 'reference|rollback|migration|source-data|fixture|oracle' -or !(Test-Path -LiteralPath "$($d.FullName)\data-final")){continue}
 if($pending.IndexOf($name,[StringComparison]::OrdinalIgnoreCase) -ge 0 -or ($processes|?{$_.IndexOf($d.FullName,[StringComparison]::OrdinalIgnoreCase) -ge 0})){continue}
 $subdirs=@(Get-ChildItem -LiteralPath $d.FullName -Directory -Recurse);if($subdirs|?{$_.Attributes -band [IO.FileAttributes]::ReparsePoint}){continue}
 if($d.Attributes -band [IO.FileAttributes]::ReparsePoint){continue}
 $all=@(Get-ChildItem -LiteralPath $d.FullName -File -Recurse)
 if($all|?{$_.Attributes -band [IO.FileAttributes]::ReparsePoint -or $_.Extension -in '.java','.jar','.rs','.ps1','.exe','.dll','.class','.zip','.7z','.msi','.blend','.fbx'}){continue}
 if($subdirs|?{$_.FullName.Substring($d.FullName.Length+1) -notmatch '^data-final(?:\\|$)'}){continue}
 $skip=@($all|?{$_.Extension -eq '.bmp' -and !$protected.Contains(($_.FullName.Substring($qa.Length+1)))})
 $keep=@($all|?{$_.Extension -ne '.bmp' -or $protected.Contains(($_.FullName.Substring($qa.Length+1)))})
 if($all.Count -lt 10 -or $keep.Count -lt 1){continue}
 $bytes=($all|Measure Length -Sum).Sum;$omit=($skip|Measure Length -Sum).Sum
 $r=$receipts[$cp];$plans.Add([pscustomobject]@{Name=$name;Checkpoint=$cp;Path=$d.FullName;SHA=$records[$cp];Receipt=$r.messageId;Files=$all.Count;KeepFiles=$keep.Count;OmittedBmp=$skip.Count;TotalBytes=$bytes;OmittedBytes=$omit;Keep=$keep})
}
$summary=[ordered]@{utc=[DateTime]::UtcNow.ToString('o');Applied=[bool]$Apply;BeforeFreeBytes=$before;BeforeQaDirectories=$beforeCount;Candidates=@($plans|Select Name,Checkpoint,SHA,Receipt,Files,KeepFiles,OmittedBmp,TotalBytes,OmittedBytes);EstimatedOmittedGiB=[math]::Round(($plans|Measure OmittedBytes -Sum).Sum/1GB,3)}
if($Apply){
 [void][IO.Directory]::CreateDirectory($archiveRoot);Add-Type -AssemblyName System.IO.Compression.FileSystem
 $done=[Collections.Generic.List[object]]::new()
 foreach($p in $plans){
  $resolved=(Resolve-Path -LiteralPath $p.Path).Path;if(!$resolved.StartsWith("$qa\",[StringComparison]::OrdinalIgnoreCase) -or (Split-Path $resolved -Leaf) -ne $p.Name){throw "Unsafe archive target $resolved"}
  if((Get-Item -LiteralPath $resolved).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Unexpected QA reparse point'}
  $zip="$archiveRoot\$($p.Name).zip";$temp="$zip.pending";if(Test-Path -LiteralPath $zip){throw "Archive already exists $zip"};if(Test-Path -LiteralPath $temp){throw "Pending zip already exists $temp"}
  $z=[IO.Compression.ZipFile]::Open($temp,[IO.Compression.ZipArchiveMode]::Create);try{foreach($f in $p.Keep){$relative=$f.FullName.Substring($resolved.Length+1).Replace('\','/');[void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($z,$f.FullName,$relative,[IO.Compression.CompressionLevel]::Optimal)}}finally{$z.Dispose()}
  $z=[IO.Compression.ZipFile]::OpenRead($temp);try{if($z.Entries.Count -ne $p.KeepFiles){throw 'Archive file count mismatch'};foreach($f in $p.Keep){$name=$f.FullName.Substring($resolved.Length+1).Replace('\','/');$e=$z.GetEntry($name);if(!$e -or $e.Length -ne $f.Length){throw "Archive size mismatch $name"};$stream=$e.Open();try{$hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream));if($hash -ne (Get-FileHash -LiteralPath $f.FullName).Hash){throw "Archive SHA mismatch $name"}}finally{$stream.Dispose()}}}finally{$z.Dispose()}
  Move-Item -LiteralPath $temp -Destination $zip
  $done.Add([pscustomobject]@{Name=$p.Name;Checkpoint=$p.Checkpoint;Receipt=$p.Receipt;SourceBytes=$p.TotalBytes;ArchiveBytes=(Get-Item -LiteralPath $zip).Length;OmittedBmp=$p.OmittedBmp;RetainedFiles=$p.KeepFiles;Archive=$zip.Substring($root.Length+1);ArchiveSHA256=(Get-FileHash -LiteralPath $zip).Hash})
  $index="$archiveRoot\archive-index.jsonl";$done[$done.Count-1]|ConvertTo-Json -Compress|Add-Content -LiteralPath $index -Encoding utf8
  Remove-Item -LiteralPath $resolved -Recurse -Force
 }
 $summary['Completed']=$done;$summary['AfterQaDirectories']=(Get-ChildItem -LiteralPath $qa -Directory).Count;$summary['AfterFreeBytes']=(Get-PSDrive D).Free;$summary['ReclaimedGiB']=[math]::Round(($summary.AfterFreeBytes-$before)/1GB,3)
}
$summary|ConvertTo-Json -Depth 8|Set-Content -LiteralPath "$root\tools\cleanup-completed\last-archive-report.json" -Encoding utf8
"Eligible completed QA folders=$($plans.Count); original GiB=$([math]::Round(($plans|Measure TotalBytes -Sum).Sum/1GB,3)); duplicate BMP omitted GiB=$($summary.EstimatedOmittedGiB)"
if($Apply){"Archived $($summary.Completed.Count); QA directories $beforeCount -> $($summary.AfterQaDirectories); reclaimed $($summary.ReclaimedGiB) GiB"}
$plans|Select Name,Checkpoint,Files,KeepFiles,OmittedBmp,@{n='GiB';e={[math]::Round($_.TotalBytes/1GB,3)}}|Format-Table -AutoSize


