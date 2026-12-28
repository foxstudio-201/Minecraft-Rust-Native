param([string]$Dir)
$ErrorActionPreference='Stop';Set-Location $Dir;$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin\java.exe'
foreach($orientation in @('forward','reverse')){
 $a=Get-Content "$Dir\run-ocean-$orientation-post.args" | Where-Object {$_ -ne ''}
 $a=$a -replace 'source-underground-ocean-','source-underground-ocean-disk-' -replace 'world-ocean-','world-ocean-disk-'
 $a[$a.Count-2]='2';$a[$a.Count-1]='-1'
 $af=Join-Path $Dir "run-ocean-disk-$orientation-post.args";$a|Set-Content $af -Encoding utf8
 $p=Start-Process $java -ArgumentList ('"@'+$af+'"') -WorkingDirectory $Dir -WindowStyle Hidden -RedirectStandardOutput "$Dir\ocean-disk-$orientation-post-stdout.log" -RedirectStandardError "$Dir\ocean-disk-$orientation-post-stderr.log" -PassThru
 if(!$p.WaitForExit(300000)){throw 'Post oracle timeout'};if($p.ExitCode){throw "Post oracle $orientation failed"}
}
'PASS'|Set-Content "$Dir\source-ocean-disk-post-exit.txt"
