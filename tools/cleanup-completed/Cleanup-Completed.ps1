param([switch]$Apply,[int]$KeepLatest=2)
$ErrorActionPreference='Stop'
$lock=[Threading.Mutex]::new($false,'Local\MinecraftRustCompletedCleanup')
if(!$lock.WaitOne(300000)){throw 'Another eligible cleanup is still in progress'}
try{
$root=(Resolve-Path 'D:\dev\26.4.1 Rust').Path;$qa=(Resolve-Path "$root\qa").Path;$target=(Resolve-Path "$root\target").Path
if($KeepLatest -lt 2){throw 'Keep two latest verified runs'}
$receipt='C:\Users\user\AppData\Local\MinecraftRustDevlog\watcher-attempts'
$contract=Get-Content "$root\xyolauncher-native.json" -Raw|ConvertFrom-Json;$records=@($contract.PSObject.Properties|?{$_.Value.checkpoint}|%{$_.Value.checkpoint})
$dirs=Get-ChildItem -LiteralPath $qa -Directory
$processes=Get-CimInstance Win32_Process|?{$_.CommandLine}|%{$_.CommandLine}
$pendingText=[Text.StringBuilder]::new()
foreach($d in $dirs){if(Test-Path -LiteralPath "$($d.FullName)\promotion-exit.txt"){continue};foreach($f in Get-ChildItem -LiteralPath $d.FullName -File -Filter '*.ps1'){[void]$pendingText.AppendLine([IO.File]::ReadAllText($f.FullName))};if(Test-Path -LiteralPath "$($d.FullName)\dry-run\src"){foreach($f in Get-ChildItem -LiteralPath "$($d.FullName)\dry-run\src" -File -Filter '*.rs'){[void]$pendingText.AppendLine([IO.File]::ReadAllText($f.FullName))}}}
foreach($f in Get-ChildItem -LiteralPath "$root\src" -File -Filter '*.rs'){[void]$pendingText.AppendLine([IO.File]::ReadAllText($f.FullName))}
$pending=$pendingText.ToString();$verified=@()
foreach($d in $dirs){
 $p="$($d.FullName)\promotion-exit.txt";if(!(Test-Path -LiteralPath $p)){continue};if((Get-Content -LiteralPath $p -Raw).Trim() -ne 'PROMOTED-CAPTURED-QUEUED'){continue}
 $pass="$($d.FullName)\regression-final-exit.txt";if(!(Test-Path -LiteralPath $pass) -or (Get-Content -LiteralPath $pass -Raw).Trim() -ne 'PASS'){continue}
 foreach($f in Get-ChildItem -LiteralPath $d.FullName -File -Filter 'Run-*-final.ps1'){
  $cp=$f.BaseName.Replace('Run-','').Replace('-final','-dev');if($records -notcontains $cp){continue};$rec=Get-ChildItem -LiteralPath $receipt -File -Filter "*native-26.4.1-$cp.json"|Select -First 1;if(!$rec){continue}
  $r=Get-Content -LiteralPath $rec.FullName -Raw|ConvertFrom-Json;if($r.state -ne 'sent' -or !$r.receipt.imagesMatch -or !$r.receipt.contentMatch -or !$r.messageId){continue};$dotPath="$root\tools\cleanup-completed\dot-deliveries\$cp.json";$gitPath="$root\tools\git-checkpoint\receipts\$cp.json";$approvalPath="$qa\visual-checkpoint-approvals\$cp.json";if(!(Test-Path $dotPath) -or !(Test-Path $gitPath) -or !(Test-Path $approvalPath)){continue};$dot=gc $dotPath -Raw|ConvertFrom-Json;$git=gc $gitPath -Raw|ConvertFrom-Json;$app=gc $approvalPath -Raw|ConvertFrom-Json;if(!$dot.dotDelivered -or $git.state -ne "pushed" -or $app.status -ne "PASS" -or $dot.candidateSha256 -ne $git.verifiedExeSha256 -or $dot.candidateSha256 -ne $app.candidateSha256){continue}
  foreach($m in [regex]::Matches([IO.File]::ReadAllText($f.FullName),'-Checkpoint\s+[''"]([^''"]+)[''"]')){$name=$m.Groups[1].Value;if($name -notmatch '^milestone-[a-z0-9-]+-live-final$'){continue};$verified+=[pscustomobject]@{Checkpoint=$cp;Version=[version]($cp.Replace('-dev',''));Reference=$d.FullName;Extended=$name;Message=$r.messageId}}
 }
}
$verified=$verified|Sort Version -Descending;$eligible=@($verified|Select -Skip $KeepLatest);$removed=[Collections.Generic.List[object]]::new();$before=(Get-PSDrive D).Free
$targetNames=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
foreach($row in $eligible){
 $full="$qa\$($row.Extended)";if(!(Test-Path -LiteralPath $full)){continue};$resolved=(Resolve-Path -LiteralPath $full).Path
 if(!$resolved.StartsWith("$qa\",[StringComparison]::OrdinalIgnoreCase) -or (Split-Path $resolved -Leaf) -ne $row.Extended){throw "Unexpected extended path $resolved"}
 if($pending.IndexOf($row.Extended,[StringComparison]::OrdinalIgnoreCase) -ge 0 -or ($processes|?{$_.IndexOf($resolved,[StringComparison]::OrdinalIgnoreCase) -ge 0})){continue}
 if((Get-Item -LiteralPath $resolved).Attributes -band [IO.FileAttributes]::ReparsePoint){continue}
 foreach($file in Get-ChildItem -LiteralPath $resolved -File -Filter '*.bmp'){
  if($file.Attributes -band [IO.FileAttributes]::ReparsePoint){continue};$p=(Resolve-Path -LiteralPath $file.FullName).Path;if(!$p.StartsWith("$resolved\",[StringComparison]::OrdinalIgnoreCase)){throw 'BMP escaped scope'}
  $removed.Add([pscustomobject]@{Checkpoint=$row.Checkpoint;Kind='redundant_extended_regression_bitmap';Path=$p.Substring($root.Length+1);Bytes=$file.Length;Receipt=$row.Message})
  if($Apply){Remove-Item -LiteralPath $p -Force}
 }
 foreach($f in Get-ChildItem -LiteralPath $row.Reference -File -Filter '*.ps1'){foreach($m in [regex]::Matches([IO.File]::ReadAllText($f.FullName),'target[\\/]([a-z0-9-]+-private)(?![a-z0-9-])',[System.Text.RegularExpressions.RegexOptions]::IgnoreCase)){[void]$targetNames.Add($m.Groups[1].Value)}}
}
foreach($name in $targetNames){
 if($pending.IndexOf($name,[StringComparison]::OrdinalIgnoreCase) -ge 0){continue};$path="$target\$name";if(!(Test-Path -LiteralPath $path)){continue}
 $resolved=(Resolve-Path -LiteralPath $path).Path;if(!$resolved.StartsWith("$target\",[StringComparison]::OrdinalIgnoreCase) -or (Split-Path $resolved -Leaf) -ne $name -or $name -notmatch '^[a-z0-9-]+-private$'){throw "Unexpected cache path $resolved"}
 if($processes|?{$_.IndexOf($resolved,[StringComparison]::OrdinalIgnoreCase) -ge 0}){continue};if((Get-Item -LiteralPath $resolved).Attributes -band [IO.FileAttributes]::ReparsePoint){continue}
 $files=@(Get-ChildItem -LiteralPath $resolved -File -Recurse);if($files|?{$_.Attributes -band [IO.FileAttributes]::ReparsePoint}){continue};$bytes=($files|Measure Length -Sum).Sum
 $removed.Add([pscustomobject]@{Checkpoint='verified_prior';Kind='completed_private_cargo_target';Path=$resolved.Substring($root.Length+1);Bytes=$bytes;Receipt='prior_verified'})
 if($Apply){Remove-Item -LiteralPath $resolved -Recurse -Force}
}
$after=(Get-PSDrive D).Free;$total=($removed|Measure Bytes -Sum).Sum
$result=[ordered]@{utc=[DateTime]::UtcNow.ToString('o');Applied=[bool]$Apply;BeforeFreeBytes=$before;AfterFreeBytes=$after;ArtifactBytes=$total;ArtifactGiB=[math]::Round($total/1GB,3);BeforeFreeGiB=[math]::Round($before/1GB,3);AfterFreeGiB=[math]::Round($after/1GB,3);count=$removed.Count;retainedLatest=@($verified|Select -First $KeepLatest|%{$_.Checkpoint});items=$removed}
$result|ConvertTo-Json -Depth 6|Set-Content -LiteralPath "$root\tools\cleanup-completed\last-cleanup-report.json" -Encoding utf8
if($Apply -and $removed.Count -gt 0){$archive="$root\tools\cleanup-completed\cleanup-"+[DateTime]::UtcNow.ToString("yyyyMMdd-HHmmss")+".json";$result|ConvertTo-Json -Depth 6|Set-Content -LiteralPath $archive -Encoding utf8}
[pscustomobject]$result|Select utc,Applied,BeforeFreeGiB,AfterFreeGiB,ArtifactGiB,count,retainedLatest|Format-List
$removed|Group Kind|%{[pscustomobject]@{Kind=$_.Name;Count=$_.Count;GiB=[math]::Round(($_.Group|Measure Bytes -Sum).Sum/1GB,3)}}|Format-Table -AutoSize


# Receipt watcher runs this only after the conservative checkpoint gate.
# Archive complete unreferenced QA outputs, preserving non-BMP contents by SHA.
if($Apply -and (Test-Path -LiteralPath "$root\tools\cleanup-completed\Archive-CompletedQA.ps1")){
 & pwsh -NoProfile -File "$root\tools\cleanup-completed\Archive-CompletedQA.ps1" -Apply
 if($LASTEXITCODE){throw 'Completed QA archive gate failed'}
}
}finally{$lock.ReleaseMutex();$lock.Dispose()}
