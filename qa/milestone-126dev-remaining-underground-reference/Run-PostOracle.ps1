param([string]$Dir)
$ErrorActionPreference='Stop';Set-Location $Dir;$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin\java.exe'
foreach($n in @('ocean','badlands','mountain','mangrove','lush','mangrove-disk')){foreach($orientation in @('forward','reverse')){
 $name=if($orientation -eq 'forward'){"run-$n.args"}else{"run-$n-reverse.args"}
 $a=(Get-Content "$Dir\$name" -Raw).Replace('RemainingUndergroundOracle','RemainingUndergroundPostOracle').Replace("source-underground-$n-$orientation.tsv","source-underground-$n-$orientation-post.tsv").Replace("world-$n-$orientation-retry","world-$n-$orientation-post").Replace("world-$n-$orientation`"","world-$n-$orientation-post`"")
 $af=Join-Path $Dir "run-$n-$orientation-post.args";$a|Set-Content $af -Encoding utf8
 $p=Start-Process $java -ArgumentList ('"@'+$af+'"') -WorkingDirectory $Dir -WindowStyle Hidden -RedirectStandardOutput "$Dir\$n-$orientation-post-stdout.log" -RedirectStandardError "$Dir\$n-$orientation-post-stderr.log" -PassThru
 try{$p.PriorityClass='BelowNormal'}catch{};if(!$p.WaitForExit(300000)){throw 'Post oracle timeout'};if($p.ExitCode){throw "Post oracle $n $orientation failed"}
 "$n $orientation PASS"|Add-Content "$Dir\source-post-progress.txt"
}}
'PASS'|Set-Content "$Dir\source-post-exit.txt"
